//! Les couleurs du bloc-notes (RG-626) : texte mis en forme, surlignages, code et accordéons.

use crate::{
    core::{
        theme_contrast::MAIN,
        themes::{self, ColorGroup, Role, ToolColors},
    },
    tools::notepad::texts::Texts,
};

#[cfg(test)]
#[path = "themes_test.rs"]
mod themes_test;

/// RG-331 : les couleurs d'un texte mis en forme.
pub const RED: Role = Role::new("text_colors", "red");
pub const ORANGE: Role = Role::new("text_colors", "orange");
pub const GREEN: Role = Role::new("text_colors", "green");
pub const BLUE: Role = Role::new("text_colors", "blue");
pub const GRAY: Role = Role::new("text_colors", "gray");

/// RG-331 : les surlignages, derrière un texte.
pub const YELLOW_MARK: Role = Role::new("highlights", "yellow");
pub const GREEN_MARK: Role = Role::new("highlights", "green");
pub const BLUE_MARK: Role = Role::new("highlights", "blue");
pub const RED_MARK: Role = Role::new("highlights", "red");

/// RG-329 : le cadre du code dans le texte.
pub const CODE_FILL: Role = Role::new("code", "fill");
pub const CODE_EDGE: Role = Role::new("code", "edge");

/// RG-616 : le cadre d'un accordéon. Dans un autre accordéon, il prend le second fond, puis ils alternent.
pub const ACCORDION_FILL: Role = Role::new("accordion", "fill");
pub const ACCORDION_NESTED_FILL: Role = Role::new("accordion", "nested_fill");
pub const ACCORDION_EDGE: Role = Role::new("accordion", "edge");

/// RG-741
pub fn color_groups(texts: &'static Texts) -> Vec<ColorGroup> {
    vec![
        ColorGroup {
            title: &texts.text_colors,
            colors: &[RED, ORANGE, GREEN, BLUE, GRAY],
        },
        ColorGroup {
            title: &texts.highlight_colors,
            colors: &[YELLOW_MARK, GREEN_MARK, BLUE_MARK, RED_MARK],
        },
        ColorGroup {
            title: &texts.code_colors,
            colors: &[CODE_FILL, CODE_EDGE],
        },
        ColorGroup {
            title: &texts.accordion_colors,
            colors: &[ACCORDION_FILL, ACCORDION_NESTED_FILL, ACCORDION_EDGE],
        },
    ]
}

pub const COLORS: ToolColors = ToolColors {
    light: include_str!("light.toml"),
    dark: include_str!("dark.toml"),
    dark_2: include_str!("dark-2.toml"),
    backgrounds,
    // RG-616 : un thème d'avant les accordéons garde l'aspect qu'il avait.
    replaced_by: &[
        (ACCORDION_FILL, themes::BACKGROUND),
        (ACCORDION_NESTED_FILL, themes::SURFACE),
        (ACCORDION_EDGE, themes::BORDER),
    ],
};

/// Les fonds d'un texte dans une note, en plus de ceux de l'appli.
const IN_NOTES: [Role; 7] = [
    YELLOW_MARK,
    GREEN_MARK,
    BLUE_MARK,
    RED_MARK,
    CODE_FILL,
    ACCORDION_FILL,
    ACCORDION_NESTED_FILL,
];
/// Ceux de la coloration du code. Le jaune marque un résultat de recherche.
const ON_CODE: [Role; 2] = [CODE_FILL, YELLOW_MARK];

fn backgrounds(text: Role) -> Vec<Role> {
    match text {
        themes::TEXT => IN_NOTES.to_vec(),
        RED | ORANGE | GREEN | BLUE | GRAY => [&MAIN[..], &IN_NOTES].concat(),
        _ if text.section == themes::SYNTAX => ON_CODE.to_vec(),
        _ => Vec::new(),
    }
}
