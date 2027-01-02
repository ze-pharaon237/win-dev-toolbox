//! L'outil Trivy (docs/cadrage/04-trivy.md) : scanner un fichier ou un projet, le suivre par tag, et voir
//! toujours ce que fait Trivy.
//! La logique est dans `domain/`, sans egui (RG-19), et l'affichage dans `ui/`.

use std::{
    io, mem,
    path::{Path, PathBuf},
    sync::{Arc, mpsc::Receiver},
};

use eframe::egui::{Context, Ui};

use super::{Answer, Closing, InvalidSettings, Tool};
use crate::{
    core::{
        i18n::{ColorTexts, Language},
        logger::Logger,
        notifications::News,
        themes::ColorGroup,
        tool_settings::ToolSettings,
        worker::Worker,
    },
    system::{
        file_dialog,
        folder::{self, CACHE, SESSION},
        free_space,
    },
    ui::components::messages::brief_message::BriefMessage,
};
use {
    domain::{
        bases::{Base, Folders},
        files::{
            accepted_file::EXTENSIONS,
            folder_search::{self, Answer as SearchAnswer, CurrentFolder},
        },
        scan::{
            FreeSpace, Scanner,
            job::{self, Job, JobEnd},
            series::{Live, SeriesEnd},
        },
        scan_list::{
            EntryId, ScanList,
            kept_scans::{KeptScans, Opening},
        },
        settings::TrivySettings,
    },
    texts::Texts,
    ui::{
        files::files_to_scan::FilesToScan,
        project_list::search_field::SearchField,
        questions::Question,
        result_block::{OpenedResult, export_dialog::Exported},
        settings_group::{self, base_row::BaseEnd},
        space_panel::Space,
    },
};

mod domain;
mod texts;
pub mod themes;
mod ui;

/// Pour le parcours de toute l'appli aussi.
#[cfg(test)]
#[path = "tests/fake_trivy_test.rs"]
pub mod fake_trivy_test;
#[cfg(test)]
#[path = "tests/trivy_test.rs"]
mod trivy_test;

/// Son nom dans le journal et dans `settings.toml`, et celui de son dossier dans `.cache/`.
const NAME: &str = "trivy";
/// RG-261 : livré à côté de l'appli.
const TRIVY_EXE: &str = "trivy.exe";
/// RG-280 : la même que dans `scripts/get-trivy.sh`, ce qu'un test vérifie.
const TRIVY_VERSION: &str = "0.77.0";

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

/// La série ou la base en cours, ou la dernière : ses messages restent lisibles après sa fin.
struct Followed {
    /// Ses lignes, dans l'ordre. Vide pour une base.
    ids: Vec<EntryId>,
    live: Arc<Live>,
}

/// Comment la dernière série, ou la dernière base, s'est terminée.
enum End {
    Cancelled,
    Crashed,
    Done(SeriesEnd),
    /// RG-318
    Base(BaseEnd),
}

/// Pourquoi rien n'a été proposé ou scanné.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Refusal {
    NotAccepted,
    /// RG-305
    OwnFile,
    OneFile,
    Busy,
    BusyWithBase,
    FolderReadOnly,
    /// Avec son chemin, affiché ici seulement.
    Unreachable(PathBuf),
    NothingFound,
}

pub struct TrivyTool {
    /// Un seul thread : jamais un scan et une base en même temps (RG-318).
    worker: Worker<Job, JobEnd>,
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
    /// RG-650 : un dossier s'ouvre dans l'Explorateur. Reçoit son chemin s'il est introuvable.
    opening_folder: Option<Receiver<Option<PathBuf>>>,
    searcher: Worker<Search, SearchAnswer>,
    /// RG-245 : le parcours en cours.
    searching: Option<Search>,
    /// RG-247 : tel qu'il est saisi.
    tag: String,
    /// RG-246 : ce qui est proposé avant un scan.
    choice: Option<FilesToScan>,
    question: Option<Question>,
    /// F-89
    list_search: SearchField,
    followed: Option<Followed>,
    is_scanning: bool,
    /// RG-318 : la base en cours de téléchargement, hors d'une série.
    downloading: Option<Base>,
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
    /// La dernière image où ses réglages étaient affichés.
    settings_frame: Option<u64>,
    settings: ToolSettings<TrivySettings>,
}

impl TrivyTool {
    /// `root` est vide si le dossier de l'appli n'est pas modifiable (RG-41).
    pub fn new(logger: Arc<Logger>, root: Option<&Path>) -> Self {
        let pick = |wanted: &Wanted| match wanted {
            Wanted::File(name) => file_dialog::pick_file(name, &EXTENSIONS),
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
            Worker::new(move |wanted: Job, cancel: &_| job::run(&scanner, &wanted, cancel));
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
            opening_folder: None,
            searcher,
            searching: None,
            tag: String::new(),
            choice: None,
            question: None,
            list_search: SearchField::default(),
            followed: None,
            is_scanning: false,
            downloading: None,
            end: None,
            opened: None,
            exporting: None,
            exported: None,
            brief: None,
            refusal: None,
            space: Space::default(),
            cleaning: None,
            was_shown: false,
            settings_frame: None,
            settings: ToolSettings::default(),
        }
    }

    /// Au premier affichage de l'outil ou de ses réglages, pour ne pas ralentir l'ouverture de l'appli.
    fn open_once(&mut self) {
        if !self.was_shown {
            self.was_shown = true;
            self.open_list();
            self.measure_space();
        }
    }

    /// RG-09, RG-318 : une série ou une base.
    fn is_busy(&self) -> bool {
        self.is_scanning || self.downloading.is_some()
    }

    /// RG-277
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
        self.open_once();
        self.follow_choice(ui);
        self.follow_search(ui);
        self.follow_folder(ui, texts);
        self.follow_opened(ui);
        self.follow_export();
        let actions = self.show(ui, texts);
        for action in actions {
            self.act(ui, texts, action);
        }
        self.show_question(ui, texts);
        self.brief.take_if(|brief| !brief.show(ui.ctx()));
    }

    fn follow(&mut self, _ctx: &Context) -> Option<News> {
        self.follow_cleaning();
        self.follow_job()
    }

    fn is_working(&self) -> bool {
        self.is_busy()
    }

    fn settings_name(&self) -> Option<&'static str> {
        Some(NAME)
    }

    fn load_settings(&mut self, values: &toml::Value) -> Result<(), InvalidSettings> {
        self.settings.load(values)
    }

    fn reset_settings(&mut self) {
        *self.settings = TrivySettings::default();
    }

    fn settings_tabs(&self, language: Language) -> Vec<&'static str> {
        settings_group::tabs(Texts::of(language))
    }

    fn show_settings(&mut self, ui: &mut Ui, tab: usize, language: Language) {
        self.show_settings_group(ui, tab, Texts::of(language));
    }

    fn theme_colors(&self, language: Language) -> Option<&'static ColorTexts> {
        Some(&Texts::of(language).theme_colors)
    }

    fn color_groups(&self, language: Language) -> Vec<ColorGroup> {
        themes::color_groups(Texts::of(language))
    }

    fn changed_settings(&mut self) -> Option<toml::Value> {
        self.settings.changed()
    }

    /// RG-06, RG-53 : un scan sera perdu. RG-301 : le reste est gardé, sans question.
    fn save_all(&mut self, _ctx: &Context) -> bool {
        let scans = self.scans.as_ref();
        scans.is_none_or(|scans| *scans.list() == ScanList::default() || scans.save().is_ok())
    }

    fn closing(&mut self, language: Language) -> Closing {
        let texts = Texts::of(language);
        let warning = match self.downloading {
            Some(_) => &texts.closing_base,
            None => &texts.closing,
        };
        Closing {
            asks: false,
            warning: (self.worker.waiting_for().is_some()).then(|| warning.clone()),
            ..Closing::default()
        }
    }

    /// RG-257, RG-258 : Trivy est arrêté et ses restes supprimés avant la fermeture.
    fn close(&mut self, ctx: &Context, _answer: Option<Answer>) -> bool {
        self.cancel_job(ctx);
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
