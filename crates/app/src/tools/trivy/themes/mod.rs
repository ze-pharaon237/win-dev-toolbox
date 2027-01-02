//! Les couleurs de Trivy (RG-626).

use crate::{
    core::{
        theme_contrast::MAIN,
        themes::{self, ColorGroup, Role, ToolColors},
    },
    tools::trivy::texts::Texts,
};

#[cfg(test)]
#[path = "themes_test.rs"]
mod themes_test;

/// RG-551 : les gravités d'une vulnérabilité.
pub const CRITICAL: Role = Role::new("severity", "critical");
pub const HIGH: Role = Role::new("severity", "high");
pub const MEDIUM: Role = Role::new("severity", "medium");
pub const LOW: Role = Role::new("severity", "low");
/// Un trait n'est pas un texte : il peut être plus vif.
pub const CRITICAL_MARK: Role = Role::new("severity", "critical_mark");
pub const HIGH_MARK: Role = Role::new("severity", "high_mark");
pub const MEDIUM_MARK: Role = Role::new("severity", "medium_mark");
pub const LOW_MARK: Role = Role::new("severity", "low_mark");

/// RG-608 : les autres.
pub const FIXED_VERSION: Role = Role::new("trivy", "fixed_version");
pub const FIXED_FILL: Role = Role::new("trivy", "fixed_fill");
/// RG-553 : ce que la recherche surligne.
pub const FOUND: Role = Role::new("trivy", "found");

/// RG-741
pub fn color_groups(texts: &'static Texts) -> Vec<ColorGroup> {
    vec![
        ColorGroup {
            title: &texts.severity_colors,
            colors: &[CRITICAL, HIGH, MEDIUM, LOW],
        },
        ColorGroup {
            title: &texts.mark_colors,
            colors: &[CRITICAL_MARK, HIGH_MARK, MEDIUM_MARK, LOW_MARK],
        },
        ColorGroup {
            title: &texts.result_block,
            colors: &[FIXED_VERSION, FIXED_FILL, FOUND],
        },
    ]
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
        // L'identifiant d'une vulnérabilité a l'aspect d'un lien.
        themes::TEXT | themes::INFO => vec![FOUND],
        CRITICAL | HIGH | MEDIUM | LOW => MAIN.to_vec(),
        FIXED_VERSION => vec![FIXED_FILL],
        _ => Vec::new(),
    }
}
