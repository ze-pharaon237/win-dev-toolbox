//! La page Réglages (F-10), une rubrique et un onglet à la fois (ADR 0052, evol-0022). Elle modifie les
//! valeurs, c'est l'appli qui les applique et les enregistre.

use eframe::egui::Ui;

use crate::{
    core::{
        i18n::Language,
        settings::Settings,
        themes::{CustomTheme, Rubric},
        updates::State,
    },
    system::folder::AppFolder,
    tools::Tool,
};

mod about_section;
mod appearance_tab;
pub mod colors_tab;
pub mod data_section;
mod log_section;
pub mod reset_dialog;
pub mod section_tabs;
pub mod settings_menu;
pub mod themes;

use section_tabs::Tab;
use themes::ThemeEditing;

/// RG-744
const MAX_WIDTH: f32 = 972.0;

/// Ce que je demande en cliquant, en plus des réglages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Request {
    OpenLogs,
    /// RG-742
    OpenAppFolder,
    CheckUpdate,
    InstallUpdate,
    /// RG-753
    ResetSettings,
    /// F-101
    BackUp,
    /// F-102
    Restore,
}

/// Une rubrique du menu. Un outil est désigné par sa place dans la liste.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Section {
    /// RG-494 : celle de la première ouverture.
    #[default]
    Appearance,
    Log,
    /// RG-766
    Data,
    About,
    Tool(usize),
}

impl Section {
    /// RG-491, RG-766 : les réglages de l'appli, dans l'ordre du menu.
    pub const APP: [Self; 4] = [Self::Appearance, Self::Log, Self::Data, Self::About];

    pub fn name(self, tools: &[Box<dyn Tool>], language: Language) -> &str {
        let texts = &language.texts().settings;
        match self {
            Self::Appearance => &texts.appearance,
            Self::Log => &texts.log,
            Self::Data => &language.texts().data.section,
            Self::About => &texts.about,
            Self::Tool(index) => tools.get(index).map_or("", |tool| tool.name(language)),
        }
    }
}

/// Ce que la page lit et modifie.
pub struct SettingsPage<'a> {
    pub section: Section,
    pub tab: Tab,
    pub settings: &'a mut Settings,
    pub themes: &'a mut ThemeEditing,
    pub language: Language,
    pub folder: &'a AppFolder,
    pub updates: State,
    pub tools: &'a mut [Box<dyn Tool>],
}

impl SettingsPage<'_> {
    /// RG-490, RG-705 : seul l'onglet choisi est affiché. Son titre est dans `section_tabs`.
    pub fn show(self, ui: &mut Ui) -> Option<Request> {
        let Self {
            section,
            tab,
            settings,
            themes,
            language,
            folder,
            updates,
            tools,
        } = self;
        // RG-04 : à la taille minimale, le menu laisse moins que cette largeur.
        ui.set_max_width(MAX_WIDTH.min(ui.available_width()));
        match (section, tab) {
            (_, Tab::Colors) => {
                colors_tab::show(ui, section, settings, themes, tools, language);
            }
            (Section::Appearance, _) => {
                appearance_tab::show(ui, settings, themes, tools, language);
            }
            (Section::Log, _) => return log_section::show(ui, settings, language, folder),
            (Section::Data, _) => return data_section::show(ui, language, folder),
            (Section::About, _) => {
                return about_section::show(ui, settings, language, folder, updates);
            }
            // RG-18 : cette page ne connaît aucun outil en particulier.
            (Section::Tool(index), Tab::Content(tab)) => {
                if let Some(tool) = tools.get_mut(index) {
                    tool.show_settings(ui, tab, language);
                }
            }
        }
        None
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

/// Le thème personnalisé actif. `None` avec un thème natif (RG-601).
pub fn custom_theme<'a>(settings: &Settings, editing: &'a ThemeEditing) -> Option<&'a CustomTheme> {
    editing.themes.get(settings.custom_theme.as_deref()?)
}
