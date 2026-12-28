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

// RG-60 : les deux fichiers ont tous les textes attendus.
#[test]
fn both_locale_files_are_complete() {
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

// RG-60 : un texte vide compte comme un texte manquant.
#[test]
fn no_text_is_empty() {
    fn check(path: &str, value: &toml::Value) {
        match value {
            toml::Value::Table(table) => {
                for (key, value) in table {
                    check(&format!("{path}/{key}"), value);
                }
            }
            toml::Value::String(text) => assert!(!text.trim().is_empty(), "{path}"),
            other => panic!("{path} is not a text: {other:?}"),
        }
    }
    for (name, source) in [("fr", FRENCH_SOURCE), ("en", ENGLISH_SOURCE)] {
        let table: toml::Table = toml::from_str(source).expect("valid TOML");
        check(name, &toml::Value::Table(table));
    }
}
