//! Les onglets d'une rubrique, sous son titre (RG-705 à RG-709).

use eframe::egui::Ui;

use super::Section;
use crate::{
    core::i18n::Language,
    tools::Tool,
    ui::{components::tab_bar, style},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    /// Désigné par sa place dans `Tool::settings_tabs`.
    Content(usize),
    /// RG-707
    Colors,
}

/// Un onglet et son nom.
pub type NamedTab = (Tab, &'static str);

/// RG-709 : le dernier onglet affiché de chaque rubrique, retenu jusqu'à la fermeture.
#[derive(Default)]
pub struct LastTabs(Vec<(Section, Tab)>);

impl LastTabs {
    /// Celui de cette rubrique, ou le premier s'il n'existe plus.
    pub fn current(&self, section: Section, tabs: &[NamedTab]) -> Tab {
        let last = self.0.iter().find(|(kept, _)| *kept == section);
        let last = last.map(|(_, tab)| *tab);
        last.filter(|tab| tabs.iter().any(|(existing, _)| existing == tab))
            .unwrap_or(Tab::Content(0))
    }

    fn keep(&mut self, section: Section, tab: Tab) {
        self.0.retain(|(kept, _)| *kept != section);
        self.0.push((section, tab));
    }
}

/// Dans l'ordre de l'écran. RG-601 : les couleurs seulement si `has_custom_theme`.
pub fn of(
    section: Section,
    tools: &[Box<dyn Tool>],
    has_custom_theme: bool,
    language: Language,
) -> Vec<NamedTab> {
    let texts = &language.texts().settings;
    let (names, has_colors) = match section {
        Section::Appearance => (Vec::new(), true),
        Section::Log | Section::Data | Section::About => (Vec::new(), false),
        Section::Tool(index) => tools.get(index).map_or((Vec::new(), false), |tool| {
            let has_colors = tool.theme_colors(language).is_some();
            (tool.settings_tabs(language), has_colors)
        }),
    };
    let names = if names.is_empty() {
        vec![&*texts.general_tab]
    } else {
        names
    };
    let tabs = names.into_iter().enumerate();
    let tabs = tabs.map(|(index, name)| (Tab::Content(index), name));
    let colors = (has_colors && has_custom_theme).then_some((Tab::Colors, &*texts.colors_tab));
    tabs.chain(colors).collect()
}

/// Le titre et les onglets, à dessiner avant la zone qui défile (RG-708). Rend l'onglet à afficher.
pub fn show(
    ui: &mut Ui,
    section: Section,
    title: &str,
    tabs: &[NamedTab],
    last: &mut LastTabs,
) -> Tab {
    // Aligné sur le contenu, qui laisse la place de sa barre de défilement.
    let room = ui.available_width() - ui.spacing().scroll.allocated_width();
    ui.set_max_width(super::MAX_WIDTH.min(room));
    ui.heading(title);
    let mut shown = last.current(section, tabs);
    // RG-706 : un onglet seul n'apprend rien.
    if tabs.len() > 1 {
        let names: Vec<&str> = tabs.iter().map(|(_, name)| *name).collect();
        let current = tabs.iter().position(|(tab, _)| *tab == shown);
        let chosen = tab_bar::show(ui, &names, current.unwrap_or_default());
        if let Some((tab, _)) = chosen.and_then(|index| tabs.get(index)) {
            shown = *tab;
            last.keep(section, shown);
            // RG-710 : cet onglet peut rendre lue une notification, dès l'image suivante.
            ui.ctx().request_repaint();
        }
    }
    ui.add_space(style::SECTION_SPACING / 2.0);
    shown
}
