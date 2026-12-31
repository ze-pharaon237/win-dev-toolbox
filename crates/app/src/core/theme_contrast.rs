//! Un texte se lit-il sur son fond ? (RG-40, RG-607). Sans affichage.

use crate::{
    core::themes::{self, Rgb, Role},
    tools,
};

#[cfg(test)]
#[path = "theme_contrast_test.rs"]
mod theme_contrast_test;

/// RG-40 : le contraste le plus faible permis, celui des règles d'accessibilité WCAG.
pub const LEAST: f64 = 4.5;

/// Les fonds de l'appli.
pub const MAIN: [Role; 3] = [
    themes::BACKGROUND,
    themes::SURFACE,
    Role::new("colors", "surface_hover"),
];

/// Les fonds où ce texte s'affiche, dans l'appli puis dans chaque outil (RG-626). Vide pour ce qui n'est
/// pas un texte.
fn backgrounds(text: Role) -> Vec<Role> {
    let mut found = match (text.section, text.key) {
        ("colors", "text_on_accent") => vec![Role::new("colors", "accent")],
        ("colors", "text" | "text_muted" | "success" | "warning" | "error" | "info")
        | (themes::SYNTAX, _) => MAIN.to_vec(),
        _ => Vec::new(),
    };
    for tool in tools::COLORS {
        found.extend((tool.backgrounds)(text));
    }
    found
}

/// RG-607 : les fonds de ce thème sur lesquels ce texte se lit mal.
pub fn hard_to_read_on(colors: &[(Role, Rgb)], text: Role) -> Vec<Role> {
    let find = |wanted: Role| {
        let found = colors.iter().find(|(role, _)| *role == wanted);
        found.map(|(_, rgb)| *rgb)
    };
    let Some(color) = find(text) else {
        return Vec::new();
    };
    let mut found = backgrounds(text);
    found.retain(|it| find(*it).is_some_and(|fill| contrast(color, fill) < LEAST));
    found
}

/// De 1 (même couleur) à 21 (noir sur blanc).
pub fn contrast(a: Rgb, b: Rgb) -> f64 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// Luminance relative, telle que la définissent les règles WCAG.
fn luminance(rgb: Rgb) -> f64 {
    let [red, green, blue] = rgb.map(|value| {
        let value = f64::from(value) / 255.0;
        if value <= 0.04045 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    });
    0.2126 * red + 0.7152 * green + 0.0722 * blue
}
