use super::*;

// Chaque fichier annonce sa langue : les textes communs sont dans la même.
#[test]
fn each_file_has_its_own_language() {
    for language in Language::ALL {
        assert_eq!(Texts::of(language).language, language);
    }
}
