//! Les couleurs d'Ansible Vault (RG-626).

use crate::{
    core::{
        theme_contrast::MAIN,
        themes::{ColorGroup, Role, ToolColors},
    },
    tools::ansible_vault::texts::Texts,
};

#[cfg(test)]
#[path = "themes_test.rs"]
mod themes_test;

/// RG-541 : la première ligne d'un vault, `$ANSIBLE_VAULT;…`.
pub const HEADER: Role = Role::new("vault", "header");

/// RG-741
pub fn color_groups(texts: &'static Texts) -> Vec<ColorGroup> {
    vec![ColorGroup {
        title: &texts.vault_colors,
        colors: &[HEADER],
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
        HEADER => MAIN.to_vec(),
        _ => Vec::new(),
    }
}
