//! La page Réglages (F-10), une rubrique à la fois (ADR 0052). Elle modifie les valeurs, c'est l'appli
//! qui les applique et les enregistre.

use std::num::NonZeroU16;

use eframe::egui::{Button, Ui, WidgetInfo, accesskit::Role};
use egui_phosphor::regular as icons;

use crate::{
    core::{
        i18n::{Language, SettingsTexts, with_version},
        settings::{LogLevel, Settings},
        themes::Rubric,
        updates::State,
        zoom::{self, ZoomMove},
    },
    system::folder::AppFolder,
    tools::Tool,
    ui::{
        components::settings::setting_row::{choices, row},
        style,
    },
};

pub mod settings_menu;
pub mod themes;

use themes::{ThemeEditing, color_block::ColorBlock, theme_list};

const MAX_WIDTH: f32 = 720.0;

/// ADR 0008 : durées proposées. `settings.toml` en accepte d'autres.
const LOG_DAYS: [u16; 4] = [7, 14, 30, 90];

/// Ce que je demande en cliquant, en plus des réglages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Request {
    OpenLogs,
    CheckUpdate,
    InstallUpdate,
}

/// Une rubrique du menu. Un outil est désigné par sa place dans la liste.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Section {
    /// RG-494 : celle de la première ouverture.
    #[default]
    Appearance,
    Log,
    Updates,
    About,
    Tool(usize),
}

impl Section {
    /// RG-491 : les réglages de l'appli, dans l'ordre du menu.
    pub const APP: [Self; 4] = [Self::Appearance, Self::Log, Self::Updates, Self::About];

    pub fn name(self, tools: &[Box<dyn Tool>], language: Language) -> &str {
        let texts = &language.texts().settings;
        match self {
            Self::Appearance => &texts.appearance,
            Self::Log => &texts.log,
            Self::Updates => &texts.updates,
            Self::About => &texts.about,
            Self::Tool(index) => tools.get(index).map_or("", |tool| tool.name(language)),
        }
    }
}

/// Ce que la page lit et modifie.
pub struct SettingsPage<'a> {
    pub section: Section,
    pub settings: &'a mut Settings,
    pub themes: &'a mut ThemeEditing,
    pub language: Language,
    pub folder: &'a AppFolder,
    pub updates: State,
    pub tools: &'a mut [Box<dyn Tool>],
}

impl SettingsPage<'_> {
    /// RG-490 : seule la rubrique choisie est affichée.
    pub fn show(self, ui: &mut Ui) -> Option<Request> {
        let Self {
            section,
            settings,
            themes,
            language,
            folder,
            updates,
            tools,
        } = self;
        // RG-04 : à la taille minimale, le menu laisse moins que cette largeur.
        ui.set_max_width(MAX_WIDTH.min(ui.available_width()));
        ui.heading(section.name(tools, language));
        ui.add_space(style::SECTION_SPACING / 2.0);
        match section {
            Section::Appearance => {
                show_appearance(ui, settings, themes, tools, language);
                show_general_colors(ui, settings, themes, tools, language);
            }
            Section::Log => return show_log(ui, settings, language, folder),
            Section::Updates => return show_updates(ui, settings, language, folder, updates),
            Section::About => show_about(ui, language, folder),
            // RG-18 : cette page ne connaît aucun outil en particulier.
            Section::Tool(index) => {
                if let Some(tool) = tools.get_mut(index) {
                    tool.show_settings(ui, language);
                }
                show_tool_colors(ui, settings, themes, tools, index, language);
            }
        }
        None
    }
}

fn show_appearance(
    ui: &mut Ui,
    settings: &mut Settings,
    editing: &mut ThemeEditing,
    tools: &[Box<dyn Tool>],
    language: Language,
) {
    let texts = &language.texts().settings;
    theme_list::show(ui, editing, settings, &rubrics(tools, language), language);
    let languages = Language::ALL.map(|choice| (choice, &*choice.texts().language_name));
    let (name, help) = (&texts.language, &texts.language_help);
    if let Some(choice) = choices(ui, name, help, language, languages) {
        settings.language = Some(choice);
    }
    show_zoom(ui, settings, texts);
}

/// RG-693
fn show_zoom(ui: &mut Ui, settings: &mut Settings, texts: &SettingsTexts) {
    let now = settings.zoom;
    row(ui, &texts.zoom, &texts.zoom_help, |ui| {
        // De droite à gauche.
        if ui.button(&texts.zoom_default).clicked() {
            settings.zoom = zoom::PLAIN;
        }
        let mut button = |ui: &mut Ui, icon, name: &str, zoom| {
            let wanted = zoom::moved(now, zoom, zoom::MOST_APP);
            let button = ui.add_enabled(wanted != now, Button::new(icon));
            // Un lecteur d'écran lit le nom, pas l'icône.
            button.widget_info(|| WidgetInfo::labeled(Role::Button, wanted != now, name));
            if button.on_hover_text(name).clicked() {
                settings.zoom = wanted;
            }
        };
        button(ui, icons::PLUS, &texts.zoom_in, ZoomMove::In);
        ui.label(format!("{now} %"));
        button(ui, icons::MINUS, &texts.zoom_out, ZoomMove::Out);
    });
}

/// RG-601, RG-602
fn show_general_colors(
    ui: &mut Ui,
    settings: &Settings,
    editing: &mut ThemeEditing,
    tools: &[Box<dyn Tool>],
    language: Language,
) {
    let Some((id, title)) = custom_theme(settings, editing, language) else {
        return;
    };
    let texts = &language.texts().themes;
    ui.add_space(style::SECTION_SPACING / 2.0);
    ui.weak(&texts.in_tools);
    let rubrics = rubrics(tools, language);
    for (title, section) in [(&*title, "colors"), (&*texts.syntax_block, "syntax")] {
        let block = ColorBlock {
            id: &id,
            title,
            texts: &language.texts().theme_colors,
            section: Some(section),
            rubrics: &rubrics,
            language,
        };
        block.show(ui, editing);
    }
}

/// Les couleurs de l'appli, puis celles de chaque outil qui en a.
pub fn rubrics(tools: &[Box<dyn Tool>], language: Language) -> Vec<Rubric<'_>> {
    let appearance = Rubric {
        name: Section::Appearance.name(tools, language),
        colors: &language.texts().theme_colors,
    };
    let of_tools = tools.iter().filter_map(|tool| {
        let colors = tool.theme_colors(language)?;
        let name = tool.name(language);
        Some(Rubric { name, colors })
    });
    [appearance].into_iter().chain(of_tools).collect()
}

/// Le thème personnalisé actif, et le titre de ses blocs. `None` avec un thème natif (RG-601).
fn custom_theme(
    settings: &Settings,
    editing: &ThemeEditing,
    language: Language,
) -> Option<(String, String)> {
    let theme = editing.themes.get(settings.custom_theme.as_deref()?)?;
    let title = &language.texts().themes.colors_of;
    Some((theme.id.clone(), title.replace("{name}", &theme.name)))
}

/// RG-603
fn show_tool_colors(
    ui: &mut Ui,
    settings: &Settings,
    editing: &mut ThemeEditing,
    tools: &[Box<dyn Tool>],
    index: usize,
    language: Language,
) {
    let texts = tools.get(index).and_then(|it| it.theme_colors(language));
    if let Some(texts) = texts
        && let Some((id, title)) = custom_theme(settings, editing, language)
    {
        ui.add_space(style::SECTION_SPACING / 2.0);
        let block = ColorBlock {
            id: &id,
            title: &title,
            texts,
            section: None,
            rubrics: &rubrics(tools, language),
            language,
        };
        block.show(ui, editing);
    }
}

fn show_log(
    ui: &mut Ui,
    settings: &mut Settings,
    language: Language,
    folder: &AppFolder,
) -> Option<Request> {
    let texts = &language.texts().settings;
    // RG-65, RG-66 : sans journal, le niveau n'a pas d'effet.
    let states = [(true, &*texts.enabled), (false, &*texts.disabled)];
    let (name, help) = (&texts.log_enabled, &texts.log_enabled_help);
    if let Some(enabled) = choices(ui, name, help, settings.log_enabled, states) {
        settings.log_enabled = enabled;
    }
    ui.add_enabled_ui(settings.log_enabled, |ui| {
        let levels = [
            (LogLevel::Error, &*texts.level_error),
            (LogLevel::Warning, &*texts.level_warning),
            (LogLevel::Info, &*texts.level_info),
            (LogLevel::Debug, &*texts.level_debug),
        ];
        let (name, help) = (&texts.log_level, &texts.log_level_help);
        if let Some(level) = choices(ui, name, help, settings.log_level, levels) {
            settings.log_level = level;
        }
    });
    let labels = LOG_DAYS.map(|days| format!("{days} {}", texts.days));
    let days = LOG_DAYS.into_iter().zip(labels.iter().map(String::as_str));
    let (name, help) = (&texts.log_days, &texts.log_days_help);
    let clicked = choices(ui, name, help, settings.log_days.get(), days);
    if let Some(days) = clicked.and_then(NonZeroU16::new) {
        settings.log_days = days;
    }
    let mut request = None;
    row(ui, &texts.log_folder, &texts.log_folder_help, |ui| {
        // RG-41 : sans dossier modifiable, il n'y a pas de journal.
        let enabled = folder.writable_root().is_some();
        let button = Button::new(&texts.open_folder);
        if ui.add_enabled(enabled, button).clicked() {
            request = Some(Request::OpenLogs);
        }
    });
    request
}

/// RG-49, RG-50 : chercher ne fait qu'annoncer, installer demande un second clic.
fn show_updates(
    ui: &mut Ui,
    settings: &mut Settings,
    language: Language,
    folder: &AppFolder,
    updates: State,
) -> Option<Request> {
    let texts = &language.texts().settings;
    let when = [
        (false, &*language.texts().common.never),
        (true, &*texts.at_startup),
    ];
    let (name, help) = (&texts.auto_update, &texts.auto_update_help);
    if let Some(auto_update) = choices(ui, name, help, settings.auto_update, when) {
        settings.auto_update = auto_update;
    }
    let status = match updates {
        State::Idle => texts.check_update_help.clone(),
        State::Checking => texts.checking.clone(),
        State::UpToDate => texts.up_to_date.clone(),
        State::Available(version) => with_version(&texts.available, version),
        State::Downloading(version) => with_version(&texts.downloading, version),
        State::Failed(failure) => language.texts().update_failures.of(failure).to_owned(),
    };
    let mut request = None;
    row(ui, &texts.check_update, &status, |ui| {
        let (label, enabled, wanted) = match updates {
            // RG-41 : sans dossier modifiable, rien ne peut être installé.
            State::Available(_) | State::Downloading(_) => (
                &texts.install,
                matches!(updates, State::Available(_)) && folder.writable_root().is_some(),
                Request::InstallUpdate,
            ),
            _ => (
                &texts.check_now,
                updates != State::Checking,
                Request::CheckUpdate,
            ),
        };
        if ui.add_enabled(enabled, Button::new(label)).clicked() {
            request = Some(wanted);
        }
    });
    request
}

fn show_about(ui: &mut Ui, language: Language, folder: &AppFolder) {
    let texts = &language.texts().settings;
    row(ui, &texts.version, env!("CARGO_PKG_VERSION"), |_ui| {});
    if let Some(root) = folder.root() {
        let path = root.display().to_string();
        row(ui, &texts.app_folder, &path, |_ui| {});
    }
}
