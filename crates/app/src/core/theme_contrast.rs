//! Un texte se lit-il sur son fond ? (RG-40, RG-607). Sans affichage.

use crate::core::themes::{Rgb, Role};

#[cfg(test)]
#[path = "theme_contrast_test.rs"]
mod theme_contrast_test;

/// RG-40 : le contraste le plus faible permis, celui des règles d'accessibilité WCAG.
pub const LEAST: f64 = 4.5;

/// Les fonds de l'appli.
const MAIN: [Role; 3] = [
    role("colors", "background"),
    role("colors", "surface"),
    role("colors", "surface_hover"),
];
/// Ceux d'un texte dans une note, en plus des précédents.
const IN_NOTES: [Role; 7] = [
    role("highlights", "yellow"),
    role("highlights", "green"),
    role("highlights", "blue"),
    role("highlights", "red"),
    role("code", "fill"),
    role("accordion", "fill"),
    role("accordion", "nested_fill"),
];
const ON_CODE: [Role; 2] = [role("code", "fill"), role("highlights", "yellow")];

const fn role(section: &'static str, key: &'static str) -> Role {
    Role { section, key }
}

/// Les fonds où ce texte s'affiche. Vide pour ce qui n'est pas un texte.
fn backgrounds(text: Role) -> Vec<Role> {
    match (text.section, text.key) {
        ("colors", "text_on_accent") => vec![role("colors", "accent")],
        ("colors", "text") => [&MAIN[..], &IN_NOTES, &[role("trivy", "found")]].concat(),
        ("colors", "info") => [&MAIN[..], &[role("trivy", "found")]].concat(),
        ("colors", "text_muted" | "success" | "warning" | "error") => MAIN.to_vec(),
        ("text_colors", _) => [&MAIN[..], &IN_NOTES].concat(),
        ("syntax", _) => [&MAIN[..], &ON_CODE].concat(),
        ("token" | "vault", _) => MAIN.to_vec(),
        ("severity", "critical" | "high" | "medium" | "low") => MAIN.to_vec(),
        ("trivy", "fixed_version") => vec![role("trivy", "fixed_fill")],
        _ => Vec::new(),
    }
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
