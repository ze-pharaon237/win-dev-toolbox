//! L'outil Trivy (docs/cadrage/04-trivy.md) : scanner un fichier ou un projet, le suivre par tag, et voir
//! toujours ce que fait Trivy.
//! La logique est dans `domain/`, sans egui (RG-19), et l'affichage dans `ui/`.

use std::{
    io, mem,
    path::{Path, PathBuf},
    sync::{Arc, mpsc::Receiver},
};

use eframe::egui::{Context, Ui};

use self::{
    domain::{
        bases::Folders,
        folder_search::{self, Answer as SearchAnswer, CurrentFolder},
        kept_scans::{KeptScans, Opening},
        scan::{FreeSpace, Scanner},
        scan_list::{EntryId, ScanList},
        series::{self, Live, Series, SeriesEnd},
        settings::TrivySettings,
    },
    texts::Texts,
    ui::{
        export_dialog::Exported, files_to_scan::FilesToScan, questions::Question,
        result_block::OpenedResult, space_panel::Space,
    },
};
use super::{Answer, Closing, InvalidSettings, Tool};
use crate::{
    core::{i18n::Language, logger::Logger, worker::Worker},
    system::{
        file_dialog,
        folder::{self, CACHE, SESSION},
        free_space,
    },
    ui::components::brief_message::BriefMessage,
};

mod domain;
mod texts;
mod ui;

/// Pour le parcours de toute l'appli aussi.
#[cfg(test)]
#[path = "fake_trivy_test.rs"]
pub mod fake_trivy_test;
#[cfg(test)]
#[path = "trivy_test.rs"]
mod trivy_test;

/// Son nom dans le journal et dans `settings.toml`, et celui de son dossier dans `.cache/`.
const NAME: &str = "trivy";
/// RG-261 : livré à côté de l'appli.
const TRIVY_EXE: &str = "trivy.exe";

/// Ce que la fenêtre de Windows doit me faire choisir.
enum Wanted {
    /// Avec le nom de la liste de fichiers.
    File(String),
    /// Avec le dossier ouvert au départ (RG-277).
    Folder(Option<PathBuf>),
    /// RG-276 : où écrire un export, avec le nom de la liste de fichiers et le nom proposé.
    NewFile { filter: String, proposed: String },
}

/// Ouvre la fenêtre de choix, et attend.
type Pick = dyn Fn(&Wanted) -> Option<PathBuf> + Send + Sync;

/// Un dossier ou un fichier à regarder (RG-245).
struct Search {
    chosen: PathBuf,
    current: Arc<CurrentFolder>,
}

/// La série en cours, ou la dernière : ses messages restent lisibles après sa fin.
struct Followed {
    /// Ses lignes, dans l'ordre.
    ids: Vec<EntryId>,
    live: Arc<Live>,
}

/// Comment la dernière série s'est terminée.
enum End {
    Cancelled,
    Crashed,
    Done(SeriesEnd),
}

/// Pourquoi rien n'a été proposé ou scanné.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Refusal {
    NotAccepted,
    /// RG-305
    OwnFile,
    OneFile,
    Busy,
    FolderReadOnly,
    /// Avec son chemin, affiché ici seulement.
    Unreachable(PathBuf),
    NothingFound,
}

pub struct TrivyTool {
    worker: Worker<Series, SeriesEnd>,
    /// RG-41 : vide si le dossier de l'appli n'est pas modifiable.
    folders: Option<Folders>,
    /// RG-277 : où garder la liste. Vide comme `folders`.
    session: Option<PathBuf>,
    /// La liste, lue au premier affichage.
    scans: Option<Arc<KeptScans>>,
    /// La liste gardée était illisible.
    is_list_set_aside: bool,
    /// J'ai déjà été prévenu à la fermeture que la liste n'est pas enregistrée.
    has_refused_closing: bool,
    /// RG-295 : Trivy ne sait pas y installer ses bases.
    is_on_network: bool,
    free_space: Arc<FreeSpace>,
    pick: Arc<Pick>,
    /// La fenêtre de choix est ouverte.
    picking: Option<Receiver<Option<PathBuf>>>,
    searcher: Worker<Search, SearchAnswer>,
    /// RG-245 : le parcours en cours.
    searching: Option<Search>,
    /// RG-247 : tel qu'il est saisi.
    tag: String,
    /// RG-246 : ce qui est proposé avant un scan.
    choice: Option<FilesToScan>,
    question: Option<Question>,
    followed: Option<Followed>,
    is_scanning: bool,
    end: Option<End>,
    /// RG-284 : un seul résultat ouvert à la fois.
    opened: Option<OpenedResult>,
    /// La fenêtre d'export est ouverte, ou le fichier s'écrit. Rien si j'annule.
    exporting: Option<Receiver<Option<Exported>>>,
    /// RG-276, RG-315 : la fin du dernier export du résultat ouvert.
    exported: Option<Exported>,
    /// RG-273
    brief: Option<BriefMessage>,
    refusal: Option<Refusal>,
    space: Space,
    /// RG-287 : une suppression est en cours.
    cleaning: Option<Receiver<io::Result<()>>>,
    was_shown: bool,
    settings: TrivySettings,
    /// Les réglages tels que l'appli les connaît.
    known_settings: TrivySettings,
}

impl TrivyTool {
    /// `root` est vide si le dossier de l'appli n'est pas modifiable (RG-41).
    pub fn new(logger: Arc<Logger>, root: Option<&Path>) -> Self {
        let pick = |wanted: &Wanted| match wanted {
            Wanted::File(name) => file_dialog::pick_file(name, &["json", "lockfile", "xml", "jar"]),
            Wanted::Folder(start) => file_dialog::pick_folder(start.as_deref()),
            Wanted::NewFile { filter, proposed } => {
                file_dialog::pick_new_file(filter, "csv", proposed)
            }
        };
        Self::with(logger, root, Arc::new(free_space::of), Arc::new(pick))
    }

    fn with(
        logger: Arc<Logger>,
        root: Option<&Path>,
        free_space: Arc<FreeSpace>,
        pick: Arc<Pick>,
    ) -> Self {
        let session = root.map(|root| root.join(SESSION).join(NAME));
        let root = root.unwrap_or(Path::new(""));
        let folders = Folders::new(root.join(CACHE).join(NAME));
        let scanner = Scanner {
            program: root.join(TRIVY_EXE),
            folders: folders.clone(),
            free_space: Arc::clone(&free_space),
            logger,
            tool: NAME,
        };
        let mut worker =
            Worker::new(move |series: Series, cancel: &_| series::run(&scanner, &series, cancel));
        // RG-305
        let own = [SESSION, CACHE].map(|folder| root.join(folder));
        let searcher = Worker::new(move |search: Search, cancel: &_| {
            folder_search::look_at(&search.chosen, &own, &search.current, cancel)
        });
        let folders = (!root.as_os_str().is_empty()).then_some(folders);
        // RG-258 : les restes d'un arrêt brutal, sans retarder l'ouverture.
        if let Some(folders) = folders.clone().filter(|folders| folders.cache.exists()) {
            worker.queue(move || folders.remove_leftovers());
        }
        Self {
            worker,
            folders,
            session,
            scans: None,
            is_list_set_aside: false,
            has_refused_closing: false,
            is_on_network: folder::is_on_network(root),
            free_space,
            pick,
            picking: None,
            searcher,
            searching: None,
            tag: String::new(),
            choice: None,
            question: None,
            followed: None,
            is_scanning: false,
            end: None,
            opened: None,
            exporting: None,
            exported: None,
            brief: None,
            refusal: None,
            space: Space::default(),
            cleaning: None,
            was_shown: false,
            settings: TrivySettings::default(),
            known_settings: TrivySettings::default(),
        }
    }

    /// RG-277 : au premier affichage seulement, pour ne pas ralentir l'ouverture de l'appli.
    fn open_list(&mut self) {
        let Some(session) = &self.session else { return };
        let (scans, opening) = KeptScans::open(session.clone());
        let scans = Arc::new(scans);
        self.is_list_set_aside = opening == Opening::SetAside;
        // Jamais après une liste illisible : tous les fichiers sembleraient en trop.
        if opening == Opening::Read {
            let scans = Arc::clone(&scans);
            // Un reste qui résiste partira une autre fois.
            self.worker.queue(move || drop(scans.remove_unlisted()));
        }
        self.scans = Some(scans);
    }
}

impl Tool for TrivyTool {
    fn icon(&self) -> &'static str {
        egui_phosphor::regular::SHIELD_CHECK
    }

    fn name(&self, language: Language) -> &str {
        &Texts::of(language).name
    }

    fn description(&self, language: Language) -> &str {
        &Texts::of(language).description
    }

    /// Un scan continue quand l'outil n'est plus affiché.
    fn ui(&mut self, ui: &mut Ui, language: Language) {
        let texts = Texts::of(language);
        if !self.was_shown {
            self.was_shown = true;
            self.open_list();
            self.measure_space();
        }
        self.follow_scan(ui);
        self.follow_choice(ui);
        self.follow_search(ui);
        self.follow_cleaning();
        self.follow_opened(ui);
        self.follow_export();
        let actions = self.show(ui, texts);
        for action in actions {
            self.act(ui, texts, action);
        }
        self.show_question(ui, texts);
        self.brief.take_if(|brief| !brief.show(ui.ctx()));
    }

    fn settings_name(&self) -> Option<&'static str> {
        Some(NAME)
    }

    fn load_settings(&mut self, values: &toml::Value) -> Result<(), InvalidSettings> {
        let settings: TrivySettings = values.clone().try_into().map_err(|_| InvalidSettings)?;
        self.known_settings = settings.clone();
        self.settings = settings;
        Ok(())
    }

    fn show_settings(&mut self, ui: &mut Ui, language: Language) {
        self.show_settings_group(ui, Texts::of(language));
    }

    fn changed_settings(&mut self) -> Option<toml::Value> {
        if self.settings == self.known_settings {
            return None;
        }
        self.known_settings = self.settings.clone();
        toml::Value::try_from(&self.settings).ok()
    }

    /// RG-06, RG-53 : un scan sera perdu. RG-301 : le reste est gardé, sans question.
    fn closing(&mut self, language: Language) -> Closing {
        Closing {
            asks: false,
            warning: (self.worker.waiting_for().is_some())
                .then(|| Texts::of(language).closing.clone()),
        }
    }

    /// RG-257, RG-258 : Trivy est arrêté et ses restes supprimés avant la fermeture.
    fn close(&mut self, _ctx: &Context, _answer: Option<Answer>) -> bool {
        self.cancel_scan();
        self.searcher.cancel();
        self.worker.finish();
        let Some(scans) = &self.scans else {
            return true;
        };
        // Un projet replié à l'instant n'est peut-être pas encore enregistré.
        if *scans.list() == ScanList::default() || scans.save().is_ok() {
            return true;
        }
        // RG-161 : prévenu une fois. Un disque plein n'empêche pas de fermer l'appli.
        mem::replace(&mut self.has_refused_closing, true)
    }
}
