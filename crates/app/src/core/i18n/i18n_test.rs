use super::*;

// RG-59 : choix de la langue au premier lancement.
#[test]
fn french_windows_gives_french_and_everything_else_gives_english() {
    for locale in ["fr-FR", "fr-CA", "fr", "FR-fr", "fr_BE"] {
        assert_eq!(
            Language::from_locale(Some(locale)),
            Language::French,
            "{locale}"
        );
    }
    // « frr » est le frison, pas le français.
    for locale in ["en-US", "de-DE", "frr-DE", ""] {
        assert_eq!(
            Language::from_locale(Some(locale)),
            Language::English,
            "{locale}"
        );
    }
    assert_eq!(Language::from_locale(None), Language::English);
}

// RG-60 : le contenu des fichiers est contrôlé dans `locale_files_test.rs`.
#[test]
fn both_locale_files_are_read() {
    assert!(parse(FRENCH_SOURCE).is_ok());
    assert!(parse(ENGLISH_SOURCE).is_ok());
}

// RG-60 : le contrôle ci-dessus échoue bien si un texte manque ou est en trop.
#[test]
fn a_missing_or_unknown_text_is_refused() {
    let missing = ENGLISH_SOURCE.replace("no_tools = \"No tools available.\"\n", "");
    assert_ne!(missing, ENGLISH_SOURCE);
    assert!(parse(&missing).is_err());

    let unknown = ENGLISH_SOURCE.replace("[home]\n", "[home]\nunknown = \"x\"\n");
    assert_ne!(unknown, ENGLISH_SOURCE);
    assert!(parse(&unknown).is_err());
}
