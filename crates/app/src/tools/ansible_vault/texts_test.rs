use super::*;

fn placeholders(text: &str) -> Vec<&str> {
    let mut found: Vec<_> = text
        .split('{')
        .skip(1)
        .filter_map(|rest| rest.split('}').next())
        .collect();
    found.sort_unstable();
    found
}

// RG-60 : tous les textes attendus, aucun vide, et les mêmes mots à remplacer dans les deux langues.
#[test]
fn both_locale_files_are_complete() {
    let table = |source: &str| -> toml::Table { toml::from_str(source).expect("valid TOML") };
    let (french, english) = (table(FRENCH_SOURCE), table(ENGLISH_SOURCE));
    for (key, value) in &french {
        let texts = [value, &english[key]].map(|value| value.as_str().expect("a text"));
        assert!(texts.iter().all(|text| !text.trim().is_empty()), "{key}");
        assert_eq!(placeholders(texts[0]), placeholders(texts[1]), "{key}");
    }
    let missing = ENGLISH_SOURCE.replace("opened = \"Decrypted\"\n", "");
    assert_ne!(missing, ENGLISH_SOURCE);
    assert!(parse(&missing).is_err());
}

// Chaque fichier annonce sa langue : les textes communs sont dans la même.
#[test]
fn each_file_has_its_own_language() {
    for language in Language::ALL {
        assert_eq!(Texts::of(language).language, language);
    }
}
