use super::*;
use crate::{core::themes::NativeTheme, test_bench::assert_readable};

// RG-331, RG-40 : chaque couleur sur les fonds de l'appli, puis chaque texte sur chaque surlignage
// et sur le fond du code.
#[test]
fn formatted_text_is_readable_in_every_native_theme() {
    let texts = [themes::TEXT, RED, ORANGE, GREEN, BLUE, GRAY];
    assert_readable(&texts, &MAIN);
    assert_readable(&texts, &IN_NOTES);
}

// RG-343, RG-40 : le code, sur son fond et sur un résultat de recherche.
#[test]
fn code_is_readable_in_every_native_theme() {
    let colors = NativeTheme::Dark.colors().into_iter();
    let syntax: Vec<_> = colors
        .map(|(role, _)| role)
        .filter(|role| role.section == themes::SYNTAX)
        .collect();
    assert_eq!(syntax.len(), 7);
    assert_readable(&syntax, &ON_CODE);
}
