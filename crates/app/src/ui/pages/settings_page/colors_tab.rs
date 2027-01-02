//! L'onglet « Couleurs » d'une rubrique, avec un thème personnalisé (RG-602, RG-603, RG-707, RG-741).

use eframe::egui::Ui;

use super::{
    Section, custom_theme, rubrics,
    themes::{ThemeEditing, color_block::ColorBlock},
};
use crate::{
    core::{
        i18n::Language,
        settings::Settings,
        themes::{self, ColorGroup, Role},
    },
    tools::Tool,
    ui::style,
};

pub fn show(
    ui: &mut Ui,
    section: Section,
    settings: &Settings,
    editing: &mut ThemeEditing,
    tools: &[Box<dyn Tool>],
    language: Language,
) {
    let Some(theme) = custom_theme(settings, editing) else {
        return;
    };
    let id = theme.id.clone();
    let texts = &language.texts().themes;
    ui.label(texts.colors_of.replace("{name}", &theme.name));
    let (names, groups) = match section {
        Section::Tool(index) => {
            let Some(tool) = tools.get(index) else { return };
            let Some(names) = tool.theme_colors(language) else {
                return;
            };
            (names, tool.color_groups(language))
        }
        _ => {
            ui.weak(&texts.in_tools);
            (&language.texts().theme_colors, app_groups(language))
        }
    };
    ui.add_space(style::SECTION_SPACING / 2.0);
    let rubrics = rubrics(tools, language);
    for group in groups {
        let block = ColorBlock {
            id: &id,
            group,
            texts: names,
            rubrics: &rubrics,
            language,
        };
        block.show(ui, editing);
    }
}

/// RG-602 : les couleurs générales et la coloration du code.
pub fn app_groups(language: Language) -> Vec<ColorGroup> {
    const fn general(key: &'static str) -> Role {
        Role::new("colors", key)
    }
    const fn syntax(key: &'static str) -> Role {
        Role::new(themes::SYNTAX, key)
    }
    const SURFACES: [Role; 4] = [
        themes::BACKGROUND,
        themes::SURFACE,
        general("surface_hover"),
        themes::BORDER,
    ];
    const TEXTS: [Role; 4] = [
        themes::TEXT,
        general("text_muted"),
        general("accent"),
        general("text_on_accent"),
    ];
    const MESSAGES: [Role; 4] = [
        general("success"),
        general("warning"),
        general("error"),
        themes::INFO,
    ];
    const CODE: [Role; 7] = [
        syntax("keyword"),
        syntax("text"),
        syntax("number"),
        syntax("comment"),
        syntax("key"),
        syntax("function"),
        syntax("kind"),
    ];
    let texts = &language.texts().themes;
    vec![
        ColorGroup {
            title: &texts.surfaces_block,
            colors: &SURFACES,
        },
        ColorGroup {
            title: &texts.texts_block,
            colors: &TEXTS,
        },
        ColorGroup {
            title: &texts.messages_block,
            colors: &MESSAGES,
        },
        ColorGroup {
            title: &texts.syntax_block,
            colors: &CODE,
        },
    ]
}
