//! La fenêtre de l'appli : la barre de titre en haut, la page choisie dessous (F-01).

use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
};

use chrono::Local;
use eframe::egui::{self, CentralPanel, Frame, Margin, ScrollArea, ViewportCommand};
use update_protocol::{Failure, Reply};

use crate::{
    core::{
        i18n::Language,
        logger::{Event, Logger},
        settings::{LoadProblem, Settings, SettingsStore},
        updates::{self, UpdateProgram, Updates},
    },
    system::{
        folder::{self, AppFolder, LOGS},
        window,
    },
    tools::Tool,
    ui::{
        components::{
            notice_bar::{self, Notice},
            title_bar,
        },
        pages::{
            home_page,
            settings_page::{self, Request},
        },
        style, theme,
    },
};

#[cfg(test)]
#[path = "app_test.rs"]
mod app_test;
#[cfg(test)]
#[path = "app_updates_test.rs"]
mod app_updates_test;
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
    pub update_program: Arc<dyn UpdateProgram>,
    /// RG-52 : l'ancienne version vient d'être remise en place.
    pub update_failed: bool,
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
    updates: Updates,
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
        if setup.update_failed {
            notices.push(Notice::UpdateNotInstalled);
            setup.logger.write(Event::UpdateRolledBack);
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
            updates: Updates::new(setup.update_program),
        }
    }

    fn language(&self) -> Language {
        self.store.values.language.unwrap_or(self.system_language)
    }

    fn show(&mut self, ui: &mut egui::Ui) {
        self.follow_update(ui.ctx());
        // Relevée avant les panneaux, qui réduisent la zone libre.
        let whole_window = ui.max_rect();
        let language = self.language();
        let before = self.view;
        title_bar::show(ui, &mut self.view, &self.tools, language);
        notice_bar::show(ui, &mut self.notices, language);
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
        // RG-147 : un outil qu'on quitte abandonne son calcul.
        if let View::Tool(index) = before
            && before != self.view
            && let Some(tool) = self.tools.get_mut(index)
        {
            tool.hidden();
        }
        window::resize_from_edges(ui, whole_window);
    }

    fn page(&mut self, ui: &mut egui::Ui) {
        let language = self.language();
        match self.view {
            View::Home => home_page::show(ui, &mut self.view, &self.tools, language),
            View::Settings => {
                let before = self.store.values.clone();
                let values = &mut self.store.values;
                let updates = self.updates.state();
                let request = settings_page::show(ui, values, language, &self.folder, updates);
                if self.store.values != before {
                    self.apply_settings(ui.ctx(), &before);
                }
                match request {
                    Some(Request::OpenLogs) => self.open_logs(),
                    Some(Request::CheckUpdate) => self.check_update(ui.ctx(), false),
                    Some(Request::InstallUpdate) => {
                        self.forget_update_notices();
                        self.updates.download(wake(ui.ctx()));
                    }
                    None => {}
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
        self.save_settings();
    }

    /// Rend vrai si les réglages sont enregistrés.
    fn save_settings(&mut self) -> bool {
        // Un nouvel essai remplace le message du précédent.
        self.notices.retain(|&n| n != Notice::SettingsNotSaved);
        let result = self.store.save();
        match &result {
            Ok(()) => self.logger.write(Event::SettingsSaved),
            Err(error) => {
                self.logger.write(Event::SettingsNotSaved(error.kind()));
                notice_bar::add(&mut self.notices, Notice::SettingsNotSaved);
            }
        }
        result.is_ok()
    }

    /// Après la première image : rien de tout cela ne retarde l'ouverture.
    fn after_opening(&mut self, ctx: &egui::Context) {
        self.clean_logs();
        if let Some(root) = self.folder.writable_root() {
            let root = root.to_owned();
            thread::spawn(move || updates::clean(&root));
        }
        // RG-49 : une fois par jour au plus, et seulement si le jour peut être noté.
        let today = Some(Local::now().date_naive());
        let values = &self.store.values;
        if values.auto_update
            && values.last_update_check != today
            && self.folder.writable_root().is_some()
        {
            self.check_update(ctx, true);
        }
    }

    fn check_update(&mut self, ctx: &egui::Context, automatic: bool) {
        self.forget_update_notices();
        self.store.values.last_update_check = Some(Local::now().date_naive());
        if self.save_settings() || !automatic {
            self.updates.check(automatic, wake(ctx));
        }
    }

    fn forget_update_notices(&mut self) {
        self.notices.retain(|notice| !notice.is_about_updates());
    }

    /// Traite la réponse de `updater.exe`, quand elle arrive.
    fn follow_update(&mut self, ctx: &egui::Context) {
        let Some(reply) = self.updates.poll() else {
            return;
        };
        let notice = match reply {
            Reply::UpToDate => {
                self.logger.write(Event::UpToDate);
                None
            }
            Reply::Available(version) => {
                self.logger.write(Event::UpdateFound(version));
                Some(Notice::UpdateAvailable(version))
            }
            Reply::Failed(failure) => {
                self.logger.write(Event::UpdateSearchFailed(failure));
                Some(Notice::UpdateSearchFailed(failure))
            }
            Reply::Ready(version, digest) => {
                // L'installation attend la fermeture de l'appli, puis la rouvre (RG-52).
                if self.updates.install(digest) {
                    self.logger.write(Event::InstallingUpdate(version));
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                } else {
                    let event = Event::UpdateSearchFailed(Failure::Unavailable);
                    self.logger.write(event);
                }
                None
            }
        };
        // Une recherche demandée affiche son résultat dans les réglages, là où je viens de cliquer.
        if let Some(notice) = notice.filter(|_| self.updates.is_automatic()) {
            notice_bar::add(&mut self.notices, notice);
        }
    }

    fn open_logs(&mut self) {
        let Some(root) = self.folder.writable_root() else {
            return;
        };
        if let Err(error) = folder::open(&root.join(LOGS)) {
            self.logger.write(Event::FolderNotOpened(error.kind()));
            notice_bar::add(&mut self.notices, Notice::FolderNotOpened);
        }
    }

    /// RG-42 : dans un autre fil, pour ne pas retarder l'affichage (RG-07).
    fn clean_logs(&self) {
        let logger = Arc::clone(&self.logger);
        thread::spawn(move || logger.clean());
    }
}

/// Redessine la fenêtre quand la réponse arrive. Sans cela, egui attendrait la souris.
fn wake(ctx: &egui::Context) -> impl FnOnce() + Send + 'static {
    let ctx = ctx.clone();
    move || ctx.request_repaint()
}

/// Style, thèmes et thème choisi.
fn install_look(ctx: &egui::Context, settings: &Settings) {
    style::install(ctx);
    theme::install(ctx);
    theme::select(ctx, settings.theme);
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let opening = !self.started.swap(true, Ordering::Relaxed);
        self.show(ui);
        if opening {
            self.after_opening(ui.ctx());
        }
    }
}
