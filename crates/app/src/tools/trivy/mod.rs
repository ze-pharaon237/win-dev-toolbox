//! L'outil Trivy (docs/cadrage/04-trivy.md) : scanner un fichier, en voyant toujours ce que fait Trivy.
//! La logique est dans `domain/`, sans egui (RG-19), et l'affichage dans `ui/`.

use std::{
    io,
    path::{Path, PathBuf},
    sync::{Arc, mpsc::Receiver},
};

use eframe::egui::{Context, Ui};

use self::{
    domain::{
        bases::Folders,
        progress::Progress,
        scan::{Failure, FreeSpace, Outcome, Request, Scanner, Success},
        settings::TrivySettings,
    },
    texts::Texts,
    ui::{questions::Question, space_panel::Space},
};
use super::{Answer, Closing, InvalidSettings, Tool};
use crate::{
    core::{i18n::Language, logger::Logger, worker::Worker},
    system::{
        file_dialog,
        folder::{self, CACHE},
        free_space,
    },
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

/// Ouvre la fenêtre de choix, et attend. Reçoit le nom de la liste de fichiers.
type PickFile = dyn Fn(&str) -> Option<PathBuf> + Send + Sync;

/// Le scan en cours, ou le dernier : ses messages restent lisibles après sa fin.
struct Followed {
    /// Seulement le nom du fichier, sans son dossier.
    name: String,
    progress: Arc<Progress>,
}

/// Un scan terminé sans résultat.
struct Stopped {
    name: String,
    reason: StopReason,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StopReason {
    Cancelled,
    Crashed,
    Failed(Failure),
}

struct Shown {
    name: String,
    success: Success,
}

/// Pourquoi un fichier n'a pas été scanné.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Refusal {
    NotAccepted,
    OneFile,
    Busy,
    FolderReadOnly,
}

pub struct TrivyTool {
    worker: Worker<Request, Outcome>,
    /// RG-41 : vide si le dossier de l'appli n'est pas modifiable.
    folders: Option<Folders>,
    /// RG-295 : Trivy ne sait pas y installer ses bases.
    is_on_network: bool,
    free_space: Arc<FreeSpace>,
    pick_file: Arc<PickFile>,
    /// La fenêtre de choix est ouverte.
    picking: Option<Receiver<Option<PathBuf>>>,
    question: Option<Question>,
    followed: Option<Followed>,
    is_scanning: bool,
    stopped: Option<Stopped>,
    /// RG-256 : le dernier résultat obtenu reste, même après un scan annulé.
    shown: Option<Shown>,
    refusal: Option<Refusal>,
    space: Space,
    /// RG-287 : une base est en train d'être supprimée.
    cleaning: Option<Receiver<io::Result<()>>>,
    was_shown: bool,
    settings: TrivySettings,
    /// Les réglages tels que l'appli les connaît.
    known_settings: TrivySettings,
}

impl TrivyTool {
    /// `root` est vide si le dossier de l'appli n'est pas modifiable (RG-41).
    pub fn new(logger: Arc<Logger>, root: Option<&Path>) -> Self {
        let pick_file =
            |name: &str| file_dialog::pick_file(name, &["json", "lockfile", "xml", "jar"]);
        Self::with(logger, root, Arc::new(free_space::of), Arc::new(pick_file))
    }

    fn with(
        logger: Arc<Logger>,
        root: Option<&Path>,
        free_space: Arc<FreeSpace>,
        pick_file: Arc<PickFile>,
    ) -> Self {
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
            Worker::new(move |request: Request, cancel: &_| scanner.run(&request, cancel));
        let folders = (!root.as_os_str().is_empty()).then_some(folders);
        // RG-258 : les restes d'un arrêt brutal, sans retarder l'ouverture.
        if let Some(folders) = folders.clone().filter(|folders| folders.cache.exists()) {
            worker.queue(move || folders.remove_leftovers());
        }
        Self {
            worker,
            folders,
            is_on_network: folder::is_on_network(root),
            free_space,
            pick_file,
            picking: None,
            question: None,
            followed: None,
            is_scanning: false,
            stopped: None,
            shown: None,
            refusal: None,
            space: Space::default(),
            cleaning: None,
            was_shown: false,
            settings: TrivySettings::default(),
            known_settings: TrivySettings::default(),
        }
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
            self.measure_space();
        }
        self.follow_scan(ui);
        self.follow_choice(ui);
        self.follow_cleaning();
        let actions = self.show(ui, texts);
        for action in actions {
            self.act(ui, texts, action);
        }
        self.show_question(ui, texts);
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

    /// RG-06, RG-53 : il n'y a rien à garder, mais un scan sera perdu.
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
        self.worker.finish();
        true
    }
}
