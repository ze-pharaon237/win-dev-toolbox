//! La fenêtre de l'appli : la barre de titre en haut, la page choisie dessous (F-01).

use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
};

use eframe::egui::{self, CentralPanel, Frame, Margin, ScrollArea};

use crate::{
    folder::{self, AppFolder, LOGS},
    home,
    i18n::Language,
    logger::{Event, Logger},
    notices::{self, Notice},
    settings::{LoadProblem, Settings, SettingsStore},
    settings_page, style, theme, title_bar,
    tools::Tool,
    window,
};

#[cfg(test)]
#[path = "app_test.rs"]
mod app_test;
#[cfg(test)]
#[path = "journey_test.rs"]
mod journey_test;

/// La page affichée. Un outil est désigné par sa place dans la liste.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    Home,
    Settings,
    Tool(usize),
}

/// Ce qui est préparé avant d'ouvrir la fenêtre.
pub struct Setup {
    pub folder: AppFolder,
    pub store: SettingsStore,
    pub problem: Option<LoadProblem>,
    pub logger: Arc<Logger>,
    /// RG-59 : utilisée tant que je n'ai pas choisi de langue.
    pub system_language: Language,
    /// Passe à vrai dès la première image : l'affichage a donc démarré (RG-17).
    pub started: Arc<AtomicBool>,
}

pub struct App {
    tools: Vec<Box<dyn Tool>>,
    view: View,
    folder: AppFolder,
    store: SettingsStore,
    logger: Arc<Logger>,
    system_language: Language,
    notices: Vec<Notice>,
    started: Arc<AtomicBool>,
}

impl App {
    pub fn new(ctx: &egui::Context, tools: Vec<Box<dyn Tool>>, setup: Setup) -> Self {
        install_look(ctx, &setup.store.values);

        let mut notices = Vec::new();
        // RG-41 : l'appli démarre quand même, et l'annonce.
        if setup.folder.writable_root().is_none() {
            notices.push(Notice::FolderReadOnly);
        }
        // RG-37 : un fichier de réglages illisible est signalé.
        if let Some(problem) = setup.problem {
            let (notice, event) = match problem {
                LoadProblem::SetAside => (Notice::SettingsSetAside, Event::SettingsSetAside),
                LoadProblem::Stuck => (Notice::SettingsStuck, Event::SettingsStuck),
            };
            notices.push(notice);
            setup.logger.write(event);
        }
        Self {
            tools,
            // RG-01 : l'appli s'ouvre sur l'accueil, sans outil choisi.
            view: View::Home,
            folder: setup.folder,
            store: setup.store,
            logger: setup.logger,
            system_language: setup.system_language,
            notices,
            started: setup.started,
        }
    }

    fn language(&self) -> Language {
        self.store.values.language.unwrap_or(self.system_language)
    }

    fn show(&mut self, ui: &mut egui::Ui) {
        // Relevée avant les panneaux, qui réduisent la zone libre.
        let whole_window = ui.max_rect();
        let language = self.language();
        title_bar::show(ui, &mut self.view, &self.tools, language);
        notices::show(ui, &mut self.notices, language);
        let frame = Frame::new()
            .fill(ui.visuals().panel_fill)
            .inner_margin(Margin::same(style::PAGE_MARGIN));
        CentralPanel::default().frame(frame).show(ui, |ui| {
            // Chaque page a sa propre position de défilement.
            ScrollArea::vertical()
                .id_salt(match self.view {
                    View::Home => "home".to_owned(),
                    View::Settings => "settings".to_owned(),
                    View::Tool(index) => format!("tool_{index}"),
                })
                .auto_shrink(false)
                .show(ui, |ui| self.page(ui));
        });
        window::resize_from_edges(ui, whole_window);
    }

    fn page(&mut self, ui: &mut egui::Ui) {
        let language = self.language();
        match self.view {
            View::Home => home::show(ui, &mut self.view, &self.tools, language),
            View::Settings => {
                let before = self.store.values.clone();
                let values = &mut self.store.values;
                let open_logs = settings_page::show(ui, values, language, &self.folder);
                if self.store.values != before {
                    self.apply_settings(ui.ctx(), &before);
                }
                if open_logs {
                    self.open_logs();
                }
            }
            View::Tool(index) => {
                // RG-03 : l'outil reste en mémoire, son contenu est donc conservé.
                if let Some(tool) = self.tools.get_mut(index) {
                    tool.ui(ui, language);
                }
            }
        }
    }

    /// RG-36 : un changement s'applique tout de suite, et il est enregistré.
    fn apply_settings(&mut self, ctx: &egui::Context, before: &Settings) {
        let values = &self.store.values;
        if values.theme != before.theme {
            theme::select(ctx, values.theme);
        }
        self.logger.configure(values);
        if values.log_days != before.log_days {
            self.clean_logs();
        }
        // Un nouvel essai remplace le message du précédent.
        self.notices.retain(|&n| n != Notice::SettingsNotSaved);
        match self.store.save() {
            Ok(()) => self.logger.write(Event::SettingsSaved),
            Err(error) => {
                self.logger.write(Event::SettingsNotSaved(error.kind()));
                notices::add(&mut self.notices, Notice::SettingsNotSaved);
            }
        }
    }

    fn open_logs(&mut self) {
        let Some(root) = self.folder.writable_root() else {
            return;
        };
        if let Err(error) = folder::open(&root.join(LOGS)) {
            self.logger.write(Event::FolderNotOpened(error.kind()));
            notices::add(&mut self.notices, Notice::FolderNotOpened);
        }
    }

    /// RG-42 : dans un autre fil, pour ne pas retarder l'affichage (RG-07).
    fn clean_logs(&self) {
        let logger = Arc::clone(&self.logger);
        thread::spawn(move || logger.clean());
    }
}

/// Style, thèmes et thème choisi.
fn install_look(ctx: &egui::Context, settings: &Settings) {
    style::install(ctx);
    theme::install(ctx);
    theme::select(ctx, settings.theme);
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // Première image : le nettoyage du journal n'a pas retardé l'ouverture.
        if !self.started.swap(true, Ordering::Relaxed) {
            self.clean_logs();
        }
        self.show(ui);
    }
}
