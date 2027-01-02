//! La fenêtre de l'appli : la barre de titre en haut, la page choisie dessous (F-01).

use std::{
    mem,
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Instant,
};

use chrono::Local;
use eframe::egui::{self, CentralPanel, Frame, Margin, ScrollArea, ViewportCommand};
use update_protocol::{Digest, Failure, Reply, Version};

use crate::{
    core::{
        i18n::Language,
        logger::{Event, Logger},
        notifications::Notifications,
        restore::{self, Ending},
        settings::{LoadProblem, OnUpdate, Settings, SettingsStore},
        themes::{CustomTheme, NativeTheme, Themes},
        updates::{Origin, State, UpdateProgram, Updates},
        window_place::WindowPlace,
        zoom,
    },
    system::{
        folder::{self, AppFolder, LOGS},
        window,
    },
    tools::{Answer, Tool},
    ui::{
        app_zoom,
        components::{
            dialogs::close_dialog::{self, Decision, Question},
            messages::notice_bar::{self, Notice},
            notifications::notification_message,
            title_bar,
        },
        pages::{
            home_page,
            settings_page::{
                Request, Section, SettingsPage, custom_theme,
                data_section::data_windows::{DataWindows, Wanted},
                reset_dialog,
                section_tabs::{self, LastTabs, NamedTab, Tab},
                settings_menu,
                themes::ThemeEditing,
            },
        },
        style, theme,
    },
};

#[cfg(test)]
#[path = "app_backup_test.rs"]
mod app_backup_test;
#[cfg(test)]
#[path = "app_closing_test.rs"]
mod app_closing_test;
#[cfg(test)]
#[path = "app_memory_test.rs"]
mod app_memory_test;
#[cfg(test)]
#[path = "app_notifications_test.rs"]
mod app_notifications_test;
#[cfg(test)]
#[path = "app_pointer_test.rs"]
mod app_pointer_test;
#[cfg(test)]
#[path = "app_settings_test.rs"]
mod app_settings_test;
#[cfg(test)]
#[path = "app_test.rs"]
mod app_test;
#[cfg(test)]
#[path = "app_themes_test.rs"]
mod app_themes_test;
#[cfg(test)]
#[path = "app_updates_test.rs"]
mod app_updates_test;
#[cfg(test)]
#[path = "app_window_test.rs"]
mod app_window_test;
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
    /// RG-775 : ce que ce lancement a trouvé à terminer.
    pub restored: Ending,
    /// Passe à vrai si l'appli doit se rouvrir une fois fermée.
    pub restarts: Arc<AtomicBool>,
}

pub struct App {
    tools: Vec<Box<dyn Tool>>,
    view: View,
    /// RG-494 : la rubrique affichée dans les Réglages, retenue jusqu'à la fermeture.
    section: Section,
    /// RG-709
    last_tabs: LastTabs,
    folder: AppFolder,
    store: SettingsStore,
    themes: ThemeEditing,
    logger: Arc<Logger>,
    system_language: Language,
    notices: Vec<Notice>,
    notifications: Notifications,
    started: Arc<AtomicBool>,
    updates: Updates,
    /// RG-748 : la dernière recherche, ou l'ouverture de l'appli.
    searched_at: Instant,
    /// RG-753 : la confirmation est affichée.
    asks_to_reset: bool,
    /// F-101, F-102. Rien sans dossier de l'appli.
    data: Option<DataWindows>,
    restarts: Arc<AtomicBool>,
    /// RG-102 : la question affichée avant de fermer.
    question: Option<Question>,
    /// La question vient d'une restauration, et pas d'une fermeture.
    asks_to_restore: bool,
    /// RG-53 : la mise à jour à installer une fois tout enregistré.
    install: Option<(Version, Digest)>,
    /// Tout est enregistré : plus rien ne retient la fenêtre.
    may_close: bool,
    /// RG-486 : la place de la fenêtre, enregistrée à la fermeture.
    place: Option<WindowPlace>,
}

impl App {
    pub fn new(ctx: &egui::Context, mut tools: Vec<Box<dyn Tool>>, mut setup: Setup) -> Self {
        let themes = Themes::load(&setup.folder);
        let mut notices = Vec::new();
        // RG-610 : le thème actif est absent ou illisible.
        let chosen = setup.store.values.custom_theme.as_deref();
        if chosen.is_some_and(|id| themes.get(id).is_none()) {
            setup.store.values.follow_windows_theme();
            notices.push(Notice::ThemeMissing);
        }
        install_look(ctx, &setup.store.values, &themes);

        // RG-41 : l'appli démarre quand même, et l'annonce.
        if setup.folder.writable_root().is_none() {
            notices.push(Notice::FolderReadOnly);
        }
        // RG-37 : un fichier de réglages illisible est signalé.
        if let Some(problem) = setup.problem {
            announce(problem, &mut notices, &setup.logger);
        }
        // ADR 0014 : chaque outil lit sa section. RG-37 : illisible, le fichier est mis de côté.
        // Tous sont lus, même après un échec.
        let mut is_readable = true;
        for tool in &mut tools {
            let section = tool
                .settings_name()
                .and_then(|name| setup.store.values.tools.get(name));
            is_readable &= section.is_none_or(|section| tool.load_settings(section).is_ok());
        }
        if !is_readable {
            let problem = setup.store.set_aside();
            announce(problem, &mut notices, &setup.logger);
        }
        if setup.update_failed {
            notices.push(Notice::UpdateNotInstalled);
            setup.logger.write(Event::UpdateRolledBack);
        }
        match setup.restored {
            Ending::Restored => {
                notices.push(Notice::Restored);
                setup.logger.write(Event::Restored);
            }
            Ending::PutBack => {
                notices.push(Notice::PreviousDataPutBack);
                setup.logger.write(Event::PreviousDataPutBack);
            }
            Ending::Nothing | Ending::Stuck => {}
        }
        let owners = tools.iter().filter_map(|tool| tool.kept_files()).collect();
        let data = DataWindows::new(setup.folder.root(), owners, Arc::clone(&setup.logger));
        Self {
            place: setup.store.values.window,
            tools,
            // RG-01 : l'appli s'ouvre sur l'accueil, sans outil choisi.
            view: View::Home,
            section: Section::default(),
            last_tabs: LastTabs::default(),
            folder: setup.folder,
            store: setup.store,
            themes: ThemeEditing::new(themes),
            logger: setup.logger,
            system_language: setup.system_language,
            notices,
            notifications: Notifications::default(),
            started: setup.started,
            updates: Updates::new(setup.update_program),
            searched_at: Instant::now(),
            asks_to_reset: false,
            data,
            restarts: setup.restarts,
            question: None,
            asks_to_restore: false,
            install: None,
            may_close: false,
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
        let section_before = self.section;
        let notifications = &self.notifications;
        let tools = &mut self.tools;
        title_bar::show(ui, &mut self.view, tools, notifications, language);
        notice_bar::show(ui, &mut self.notices, language);
        if self.view == View::Settings {
            settings_menu::show(ui, &mut self.section, &self.tools, language);
        }
        let margin = match self.view {
            View::Tool(index) => self.tools.get(index).map(|tool| tool.page_margin()),
            _ => None,
        };
        let frame = Frame::new()
            .fill(ui.visuals().panel_fill)
            .inner_margin(Margin::same(margin.unwrap_or(style::PAGE_MARGIN)));
        CentralPanel::default().frame(frame).show(ui, |ui| {
            // RG-708 : le titre et les onglets des Réglages ne défilent pas.
            let tab = (self.view == View::Settings).then(|| self.show_settings_header(ui));
            // Chaque page a sa propre position de défilement, et chaque onglet des Réglages (RG-492, RG-708).
            ScrollArea::vertical()
                .id_salt(match self.view {
                    View::Home => "home".to_owned(),
                    View::Settings => format!("settings_{:?}_{tab:?}", self.section),
                    View::Tool(index) => format!("tool_{index}"),
                })
                .auto_shrink(false)
                .show(ui, |ui| self.page(ui));
        });
        // RG-31 : cliquer sur le message ouvre l'outil concerné.
        if let Some(tool) = notification_message::show(ui, &mut self.notifications, language) {
            self.view = View::Tool(tool);
        }
        if before != self.view || section_before != self.section {
            // RG-32 : la page ouverte peut rendre lue une notification, dès l'image suivante.
            ui.ctx().request_repaint();
        }
        // RG-147 : un outil qu'on quitte abandonne son calcul.
        if let View::Tool(index) = before
            && before != self.view
            && let Some(tool) = self.tools.get_mut(index)
        {
            tool.hidden(ui.ctx());
        }
        self.save_tool_settings();
        // Une seule fenêtre à la fois, même dans l'image où la précédente se ferme.
        let has_question = self.question.is_some();
        self.show_question(ui.ctx());
        self.show_reset_question(ui.ctx());
        if !has_question {
            self.show_data_windows(ui.ctx());
        }
        window::resize_from_edges(ui, whole_window);
        self.follow_zoom_keys(ui.ctx());
    }

    /// RG-693, RG-694 : en dernier, pour laisser ces touches à une note qui a le clavier (RG-685).
    fn follow_zoom_keys(&mut self, ctx: &egui::Context) {
        let Some(zoom) = app_zoom::take_key(ctx) else {
            return;
        };
        let before = self.store.values.clone();
        self.store.values.zoom = zoom::moved(before.zoom, zoom, zoom::MOST_APP);
        if self.store.values != before {
            self.apply_settings(ctx, &before);
        }
    }

    /// RG-705, RG-707 : les onglets de la rubrique choisie.
    fn section_tabs(&self) -> Vec<NamedTab> {
        let has_custom_theme = custom_theme(&self.store.values, &self.themes).is_some();
        section_tabs::of(self.section, &self.tools, has_custom_theme, self.language())
    }

    fn shown_tab(&self) -> Tab {
        self.last_tabs.current(self.section, &self.section_tabs())
    }

    fn show_settings_header(&mut self, ui: &mut egui::Ui) -> Tab {
        let (section, tabs) = (self.section, self.section_tabs());
        let title = section.name(&self.tools, self.language());
        section_tabs::show(ui, section, title, &tabs, &mut self.last_tabs)
    }

    fn page(&mut self, ui: &mut egui::Ui) {
        let language = self.language();
        match self.view {
            View::Home => home_page::show(ui, &mut self.view, &self.tools, language),
            View::Settings => {
                let before = self.store.values.clone();
                let tab = self.shown_tab();
                let page = SettingsPage {
                    section: self.section,
                    tab,
                    settings: &mut self.store.values,
                    themes: &mut self.themes,
                    language,
                    folder: &self.folder,
                    updates: self.updates.state(),
                    tools: &mut self.tools,
                };
                let request = page.show(ui);
                if self.store.values != before {
                    self.apply_settings(ui.ctx(), &before);
                }
                self.follow_theme(ui.ctx());
                match request {
                    Some(Request::OpenLogs) => self.open_logs(),
                    Some(Request::OpenAppFolder) => self.open_app_folder(),
                    Some(Request::CheckUpdate) => self.check_update(ui.ctx(), Origin::Click),
                    Some(Request::InstallUpdate) => self.install_update(ui.ctx()),
                    Some(Request::ResetSettings) => self.asks_to_reset = true,
                    Some(Request::BackUp) => self.back_up(ui.ctx()),
                    Some(Request::Restore) => {
                        if let Some(data) = &mut self.data {
                            data.restore(ui.ctx(), language);
                        }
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
        if values.theme != before.theme
            || values.theme_variant != before.theme_variant
            || values.custom_theme != before.custom_theme
        {
            // RG-610 : un thème vient d'être choisi.
            self.notices.retain(|&n| n != Notice::ThemeMissing);
            apply_theme(ctx, values, &self.themes.themes);
            ctx.request_repaint();
        }
        app_zoom::apply(ctx, values.zoom);
        self.logger.configure(values);
        if values.log_days != before.log_days {
            self.clean_logs();
        }
        self.save_settings();
    }

    /// RG-605 : l'aperçu d'une couleur, et l'échec d'un enregistrement. RG-610 : le thème actif a disparu.
    fn follow_theme(&mut self, ctx: &egui::Context) {
        if self.themes.take_change() {
            apply_theme(ctx, &self.store.values, &self.themes.themes);
            ctx.request_repaint();
        }
        if self.themes.take_loss() {
            notice_bar::add(&mut self.notices, Notice::ThemeMissing);
        }
        if let Some(error) = self.themes.take_failure() {
            self.logger.write(Event::SettingsNotSaved(error));
            notice_bar::add(&mut self.notices, Notice::SettingsNotSaved);
        }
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
            self.updates.clean(root.to_owned());
            // RG-775 : les anciennes données d'une restauration terminée.
            let root = root.to_owned();
            thread::spawn(move || restore::clean(&root));
        }
        if self.searches_alone() {
            self.check_update(ctx, Origin::Startup);
        }
    }

    /// RG-748. RG-41 : sans dossier modifiable, rien ne pourrait être installé.
    fn searches_alone(&self) -> bool {
        self.store.values.auto_update && self.folder.writable_root().is_some()
    }

    fn check_update(&mut self, ctx: &egui::Context, origin: Origin) {
        self.forget_update_notices();
        self.searched_at = Instant::now();
        let now = Local::now().naive_local();
        self.store.values.note_update_check(now);
        self.save_settings();
        self.updates.check(origin, wake(ctx));
    }

    /// RG-748 : appelé aussi quand la fenêtre est réduite. Entre deux recherches, l'appli dort.
    fn follow_interval(&mut self, ctx: &egui::Context) {
        let interval = self.store.values.update_interval.duration();
        let Some(interval) = interval.filter(|_| self.searches_alone()) else {
            return;
        };
        // RG-751
        if !self.updates.can_search_again() {
            return;
        }
        let left = interval.saturating_sub(self.searched_at.elapsed());
        if left.is_zero() {
            self.check_update(ctx, Origin::Interval);
        } else {
            ctx.request_repaint_after(left);
        }
    }

    /// RG-750 : une version déjà téléchargée s'installe tout de suite.
    fn install_update(&mut self, ctx: &egui::Context) {
        self.forget_update_notices();
        match self.updates.state() {
            State::Ready(version, digest) => self.start_install(ctx, version, digest),
            _ => self.updates.download_to_install(wake(ctx)),
        }
    }

    /// RG-53 : la même question que pour fermer. L'installation vient ensuite.
    fn start_install(&mut self, ctx: &egui::Context, version: Version, digest: Digest) {
        // Un second clic pendant la fermeture ne lance pas une seconde installation.
        if self.may_close {
            return;
        }
        self.install = Some((version, digest));
        if self.ask_before_closing(ctx) {
            self.close(ctx, None);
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
                // RG-749 : le message attend que le fichier soit prêt.
                if self.searches_alone() && self.store.values.on_update == OnUpdate::Download {
                    self.updates.download(wake(ctx));
                    None
                } else {
                    Some(Notice::UpdateAvailable(version))
                }
            }
            Reply::Failed(failure) => {
                self.logger.write(Event::UpdateSearchFailed(failure));
                // RG-751 : un PC hors ligne aurait le même message toutes les heures.
                let is_shown = self.updates.origin() != Origin::Interval;
                is_shown.then_some(Notice::UpdateSearchFailed(failure))
            }
            Reply::Ready(version, digest) if self.updates.installs_next() => {
                self.start_install(ctx, version, digest);
                None
            }
            Reply::Ready(version, _) => {
                self.logger.write(Event::UpdateDownloaded(version));
                Some(Notice::UpdateReady(version))
            }
        };
        // Une recherche demandée affiche son résultat dans les réglages, là où je viens de cliquer.
        if let Some(notice) = notice.filter(|_| self.updates.origin() != Origin::Click) {
            notice_bar::add(&mut self.notices, notice);
        }
    }

    /// ADR 0014 : un réglage d'outil suit le même chemin que les autres.
    fn save_tool_settings(&mut self) {
        if self.take_tool_settings() {
            self.save_settings();
        }
    }

    /// Rend vrai si la section d'un outil a changé.
    fn take_tool_settings(&mut self) -> bool {
        let mut has_changed = false;
        for tool in &mut self.tools {
            if let (Some(name), Some(section)) = (tool.settings_name(), tool.changed_settings()) {
                self.store.values.tools.insert(name.to_owned(), section);
                has_changed = true;
            }
        }
        has_changed
    }

    fn show_reset_question(&mut self, ctx: &egui::Context) {
        if !self.asks_to_reset {
            return;
        }
        if let Some(is_confirmed) = reset_dialog::show(ctx, self.language()) {
            self.asks_to_reset = false;
            if is_confirmed {
                self.reset_settings(ctx);
            }
        }
    }

    /// RG-753
    fn reset_settings(&mut self, ctx: &egui::Context) {
        let before = self.store.values.clone();
        self.store.values.reset();
        for tool in &mut self.tools {
            tool.reset_settings();
        }
        self.take_tool_settings();
        self.apply_settings(ctx, &before);
    }

    /// RG-767 : ce qui attend d'être enregistré l'est d'abord.
    fn back_up(&mut self, ctx: &egui::Context) {
        let mut is_saved = true;
        if self.folder.writable_root().is_some() {
            for tool in &mut self.tools {
                is_saved &= tool.save_all(ctx);
            }
            self.take_tool_settings();
            is_saved &= self.save_settings();
        }
        if let Some(data) = &mut self.data {
            data.back_up(ctx, is_saved);
        }
    }

    fn show_data_windows(&mut self, ctx: &egui::Context) {
        let language = self.language();
        let Some(data) = &mut self.data else { return };
        match data.show(ctx, language) {
            None => {}
            Some(Wanted::BackUp) => self.back_up(ctx),
            Some(Wanted::Restore) => self.ask_before_restoring(ctx),
            Some(Wanted::Restart) => self.restart(ctx),
        }
    }

    /// RG-457 : un fichier ouvert sur place n'est pas remplacé. Ses changements se perdraient sans question.
    fn ask_before_restoring(&mut self, ctx: &egui::Context) {
        let language = self.language();
        let tools = self.tools.iter_mut();
        let unsaved = tools.flat_map(|tool| tool.closing(language).unsaved);
        let question = Question::new(unsaved.collect(), Vec::new(), Vec::new());
        if question.is_needed() {
            self.asks_to_restore = true;
            self.question = Some(question);
            ctx.request_repaint();
        } else if let Some(data) = &mut self.data {
            data.prepare(ctx);
        }
    }

    /// RG-775 : ferme l'appli, que `main` rouvre. Si un contenu n'est pas en sûreté, rien ne change.
    fn restart(&mut self, ctx: &egui::Context) {
        if self.close_tools(ctx, None) {
            self.restarts.store(true, Ordering::Relaxed);
            ctx.send_viewport_cmd(ViewportCommand::Close);
        } else if let Some(data) = &mut self.data {
            data.stay();
        }
    }

    /// F-12 : ce que les outils viennent de terminer, affichés ou non.
    fn follow_tools(&mut self, ctx: &egui::Context) {
        let is_in_front = window::is_in_front(ctx);
        let view = self.view;
        // RG-321, RG-495, RG-710 : ce que je peux voir en ce moment, l'onglet de ses réglages compris.
        let in_settings = (view == View::Settings).then(|| (self.section, self.shown_tab()));
        let is_shown = |tool: usize, tab: Option<usize>| {
            let place = tab.map(|tab| (Section::Tool(tool), Tab::Content(tab)));
            let is_in_settings = place.is_some() && place == in_settings;
            is_in_front && (view == View::Tool(tool) || is_in_settings)
        };
        for (index, tool) in self.tools.iter_mut().enumerate() {
            let Some(news) = tool.follow(ctx) else {
                continue;
            };
            if is_shown(index, news.settings_tab) {
                continue;
            }
            // RG-34
            if !is_in_front {
                window::ask_for_attention(ctx);
            }
            self.notifications.receive(index, news);
        }
        self.notifications.see(is_shown);
    }

    /// Avant chaque image, et aussi quand la fenêtre est réduite : elle peut alors se fermer depuis
    /// la barre des tâches.
    fn follow_window(&mut self, ctx: &egui::Context) {
        if let View::Tool(index) = self.view
            && let Some(tool) = self.tools.get_mut(index)
        {
            tool.tick(ctx);
        }
        self.follow_tools(ctx);
        self.follow_interval(ctx);
        self.place = window::current_place(ctx, self.place);
        let is_closing = ctx.input(|input| input.viewport().close_requested());
        if !is_closing || self.may_close {
            return;
        }
        // RG-06 : sans rien à demander ni à perdre, l'appli se ferme sans question.
        if self.question.is_some() || !self.ask_before_closing(ctx) || !self.close_tools(ctx, None)
        {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
        }
    }

    /// RG-102 : rend vrai s'il n'y a rien à demander. Sinon, la question s'affiche.
    fn ask_before_closing(&mut self, ctx: &egui::Context) -> bool {
        let language = self.language();
        let mut tools = Vec::new();
        let mut warnings = Vec::new();
        let mut unsaved = Vec::new();
        for tool in &mut self.tools {
            let closing = tool.closing(language);
            if closing.asks {
                tools.push(tool.name(language).to_owned());
            }
            warnings.extend(closing.warning);
            unsaved.extend(closing.unsaved);
        }
        let question = Question::new(unsaved, tools, warnings);
        if !question.is_needed() {
            return true;
        }
        self.question = Some(question);
        // Une fenêtre réduite ne montrerait pas la question.
        window::bring_to_front(ctx);
        false
    }

    fn show_question(&mut self, ctx: &egui::Context) {
        let language = self.language();
        let Some(question) = &mut self.question else {
            return;
        };
        let Some(decision) = close_dialog::show(ctx, question, language) else {
            return;
        };
        if let Decision::Unsaved(saves) = decision {
            // RG-457 : la réponse attend la fermeture. « Annuler » ensuite ne perd donc rien.
            for tool in &mut self.tools {
                tool.answer_unsaved(saves);
            }
            question.unsaved.clear();
            if question.is_needed() {
                ctx.request_repaint();
                return;
            }
        }
        self.question = None;
        let is_restoring = mem::take(&mut self.asks_to_restore);
        if is_restoring && let Some(data) = &mut self.data {
            match decision {
                Decision::Stay => data.stay(),
                _ => data.prepare(ctx),
            }
            ctx.request_repaint();
            return;
        }
        match decision {
            Decision::Stay => self.stay_open(),
            Decision::Unsaved(_) => self.close(ctx, None),
            Decision::Close(answer) => self.close(ctx, answer),
        }
    }

    /// Range tout, puis ferme la fenêtre ou lance l'installation.
    fn close(&mut self, ctx: &egui::Context, answer: Option<Answer>) {
        if !self.close_tools(ctx, answer) {
            return;
        }
        if let Some((version, digest)) = self.install.take() {
            // L'installation attend la fermeture de l'appli, puis la rouvre (RG-52).
            if !self.updates.install(digest) {
                let event = Event::UpdateSearchFailed(Failure::Unavailable);
                self.logger.write(event);
                self.may_close = false;
                return;
            }
            self.logger.write(Event::InstallingUpdate(version));
        }
        ctx.send_viewport_cmd(ViewportCommand::Close);
    }

    /// RG-161 : si un contenu à garder n'est pas en sûreté, l'appli reste ouverte et le dit.
    fn close_tools(&mut self, ctx: &egui::Context, answer: Option<Answer>) -> bool {
        self.notices
            .retain(|&notice| notice != Notice::ContentNotSaved);
        let failures = self.tools.iter_mut().filter_map(|tool| {
            let is_closed = tool.close(ctx, answer);
            (!is_closed).then_some(())
        });
        self.may_close = failures.count() == 0;
        // RG-103 : la réponse retenue.
        self.save_tool_settings();
        if self.may_close {
            self.save_place();
            if let Some(data) = &mut self.data {
                data.close();
            }
        } else {
            notice_bar::add(&mut self.notices, Notice::ContentNotSaved);
            self.stay_open();
        }
        self.may_close
    }

    /// RG-486 : un échec est noté au journal, sans retenir la fenêtre.
    fn save_place(&mut self) {
        if self.store.values.window != self.place {
            self.store.values.window = self.place;
            self.save_settings();
        }
    }

    /// RG-750 : la mise à jour, déjà téléchargée, attendra un autre clic sur « Installer ».
    fn stay_open(&mut self) {
        self.install = None;
    }

    fn open_logs(&mut self) {
        let Some(root) = self.folder.writable_root() else {
            return;
        };
        let logs = root.join(LOGS);
        self.open_folder(&logs);
    }

    /// RG-742 : même si rien ne peut y être écrit.
    fn open_app_folder(&mut self) {
        if let Some(root) = self.folder.root().map(Path::to_owned) {
            self.open_folder(&root);
        }
    }

    fn open_folder(&mut self, path: &Path) {
        if let Err(error) = folder::open(path) {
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

/// RG-37 : à l'écran et dans le journal.
fn announce(problem: LoadProblem, notices: &mut Vec<Notice>, logger: &Logger) {
    let (notice, event) = match problem {
        LoadProblem::SetAside => (Notice::SettingsSetAside, Event::SettingsSetAside),
        LoadProblem::Stuck => (Notice::SettingsStuck, Event::SettingsStuck),
    };
    notice_bar::add(notices, notice);
    logger.write(event);
}

/// Redessine la fenêtre quand la réponse arrive. Sans cela, egui attendrait la souris.
fn wake(ctx: &egui::Context) -> impl FnOnce() + Send + 'static {
    let ctx = ctx.clone();
    move || ctx.request_repaint()
}

/// Style, thèmes et thème choisi.
fn install_look(ctx: &egui::Context, settings: &Settings, themes: &Themes) {
    style::install(ctx);
    app_zoom::apply(ctx, settings.zoom);
    apply_theme(ctx, settings, themes);
}

/// Le thème choisi, natif ou personnalisé.
fn apply_theme(ctx: &egui::Context, settings: &Settings, themes: &Themes) {
    let custom = settings.custom_theme.as_deref();
    let custom = custom.and_then(|id| themes.get(id));
    let custom = custom.map(CustomTheme::to_toml);
    let is_dark_2 = settings.native_theme() == Some(NativeTheme::Dark2);
    let native = is_dark_2.then(|| NativeTheme::Dark2.source());
    theme::show_instead(ctx, custom.or(native).as_deref());
    theme::select(ctx, settings.theme);
}

impl eframe::App for App {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.follow_window(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let opening = !self.started.swap(true, Ordering::Relaxed);
        self.show(ui);
        if opening {
            self.after_opening(ui.ctx());
        }
    }
}
