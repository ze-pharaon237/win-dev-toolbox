use super::*;

// RG-60 : les deux fichiers ont tous les textes attendus, et aucun n'est vide.
#[test]
fn both_locale_files_are_complete() {
    for source in [FRENCH_SOURCE, ENGLISH_SOURCE] {
        assert!(parse(source).is_ok());
        let table: toml::Table = toml::from_str(source).expect("valid TOML");
        for (key, value) in &table {
            let text = value.as_str().expect("a text");
            assert!(!text.trim().is_empty(), "{key}");
        }
    }
    let missing = ENGLISH_SOURCE.replace("unsigned = \"Unsigned\"\n", "");
    assert_ne!(missing, ENGLISH_SOURCE);
    assert!(parse(&missing).is_err());
}

// Un mot à remplacer oublié dans une langue s'afficherait tel quel, ou manquerait.
#[test]
fn both_languages_have_the_same_placeholders() {
    fn placeholders(text: &str) -> Vec<&str> {
        let mut found: Vec<_> = text
            .split('{')
            .skip(1)
            .filter_map(|rest| rest.split('}').next())
            .collect();
        found.sort_unstable();
        found
    }
    let french: toml::Table = toml::from_str(FRENCH_SOURCE).expect("valid TOML");
    let english: toml::Table = toml::from_str(ENGLISH_SOURCE).expect("valid TOML");
    for (key, value) in &french {
        let text = |value: &toml::Value| value.as_str().unwrap_or_default().to_owned();
        let (french, english) = (text(value), text(&english[key]));
        assert_eq!(placeholders(&french), placeholders(&english), "{key}");
    }
}

// RG-73, RG-128 : l'heure locale dépend du PC, le reste est fixe.
#[test]
fn a_date_shows_the_local_time_and_the_gap() {
    let at = 1_798_458_480;
    let local = DateTime::from_timestamp(at, 0)
        .expect("valid date")
        .with_timezone(&Local);
    let french = Texts::of(Language::French);
    let date = local.format("%d/%m/%Y %H:%M");
    assert_eq!(
        french.date_value(DateValue::At(at), at - 48 * 60),
        format!("{date}, dans 48 min")
    );
    assert_eq!(
        french.date_value(DateValue::At(at), at),
        format!("{date}, maintenant")
    );
    assert_eq!(
        french.date_value(DateValue::Milliseconds(at), at),
        format!("En millisecondes : {date}")
    );
    assert_eq!(
        french.date_value(DateValue::Invalid, at),
        "Pas une date valable"
    );
    let english = Texts::of(Language::English);
    let expired = Validity::Expired { since: at };
    assert_eq!(english.validity(expired, at + 7200), "Expired 2 h ago");
    let current = Validity::Current { until: at };
    assert_eq!(
        french.validity(current, at - 400 * 86_400),
        "En cours, expire dans 1 an"
    );
}

#[test]
fn sizes_are_short() {
    let french = Texts::of(Language::French);
    assert_eq!(french.size(12), "12 octets");
    assert_eq!(french.size(250 * KILOBYTE), "250 Ko");
    assert_eq!(french.size(MEGABYTE), "1 Mo");
    assert_eq!(french.size(MEGABYTE * 5 / 4), "1,2 Mo");
    assert_eq!(french.size(20 * MEGABYTE), "20 Mo");
    let english = Texts::of(Language::English);
    assert_eq!(english.size(MEGABYTE * 3 / 2), "1.5 MB");
}
