//! Les couleurs du JWT (RG-626) : les trois parties d'un token (RG-504).

use crate::{
    core::{
        theme_contrast::MAIN,
        themes::{ColorGroup, Role, ToolColors},
    },
    tools::jwt::texts::Texts,
};

#[cfg(test)]
#[path = "themes_test.rs"]
mod themes_test;

pub const HEADER: Role = Role::new("token", "header");
pub const CONTENT: Role = Role::new("token", "content");
pub const SIGNATURE: Role = Role::new("token", "signature");

/// RG-741
pub fn color_groups(texts: &'static Texts) -> Vec<ColorGroup> {
    vec![ColorGroup {
        title: &texts.token_colors,
        colors: &[HEADER, CONTENT, SIGNATURE],
    }]
}

pub const COLORS: ToolColors = ToolColors {
    light: include_str!("light.toml"),
    dark: include_str!("dark.toml"),
    dark_2: include_str!("dark-2.toml"),
    backgrounds,
    replaced_by: &[],
};

fn backgrounds(text: Role) -> Vec<Role> {
    match text {
        HEADER | CONTENT | SIGNATURE => MAIN.to_vec(),
        _ => Vec::new(),
    }
}
