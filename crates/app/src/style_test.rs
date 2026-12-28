use super::*;

fn proportional(fonts: &FontDefinitions) -> &[String] {
    &fonts.families[&FontFamily::Proportional]
}

// ADR 0005 : la police de Windows passe devant, les icônes restent disponibles.
#[test]
fn system_font_comes_first_when_present() {
    let fonts = fonts(Some(vec![0, 1, 0, 0]));
    assert_eq!(proportional(&fonts)[..2], [SYSTEM_FONT, "phosphor"]);
}

// ADR 0005 : sans la police de Windows, celle de l'exe la remplace.
#[test]
fn built_in_font_is_the_fallback() {
    let fonts = fonts(None);
    assert_ne!(proportional(&fonts)[0], "phosphor");
    assert!(!fonts.font_data.contains_key(SYSTEM_FONT));
}

#[test]
fn a_file_that_is_not_a_font_is_refused() {
    assert!(is_truetype(&[0, 1, 0, 0, 42]));
    assert!(!is_truetype(b"text"));
    assert!(!is_truetype(&[]));
}
