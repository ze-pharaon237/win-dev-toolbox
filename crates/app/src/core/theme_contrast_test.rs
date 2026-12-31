use super::*;
use crate::core::themes::NativeTheme;

#[test]
fn contrast_formula_matches_known_values() {
    let (black, white) = ([0; 3], [255; 3]);
    assert!((contrast(black, white) - 21.0).abs() < 0.01);
    assert!((contrast(white, white) - 1.0).abs() < 0.01);
}

// RG-40, RG-607 : un thème livré n'a aucun avertissement.
#[test]
fn native_themes_are_easy_to_read() {
    for theme in NativeTheme::ALL {
        let colors = theme.colors();
        for (role, _) in &colors {
            let found = hard_to_read_on(&colors, *role);
            assert!(found.is_empty(), "{theme:?} {role:?}: {found:?}");
        }
    }
}

// Une faute de frappe dans un nom de fond le rendrait invisible.
#[test]
fn every_background_exists_in_a_theme() {
    let colors = NativeTheme::Dark.colors();
    let mut seen = 0;
    for (role, _) in &colors {
        for background in backgrounds(*role) {
            seen += 1;
            assert!(colors.iter().any(|(it, _)| *it == background));
        }
    }
    assert!(seen > 100, "{seen}");
}

// RG-607 : blanc sur blanc. Seul le texte est signalé, avec les fonds concernés.
#[test]
fn a_text_like_its_background_is_reported() {
    let mut colors = NativeTheme::Dark.colors();
    let surface = role("colors", "surface");
    for (role, rgb) in &mut colors {
        if *role == surface {
            *rgb = [255; 3];
        }
    }
    let text = role("colors", "text");
    assert_eq!(hard_to_read_on(&colors, text), [surface]);
    assert!(hard_to_read_on(&colors, surface).is_empty());
}
