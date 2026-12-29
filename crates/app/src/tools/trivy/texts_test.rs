use super::*;
use crate::tools::trivy::domain::{disk_space::Shortage, settings::GIGABYTE};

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
    let missing = ENGLISH_SOURCE.replace("clean = \"No vulnerabilities\"\n", "");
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

// RG-250, RG-253, RG-292 : les textes que la fiche donne en exemple.
#[test]
fn sizes_and_times_are_readable() {
    let texts = Texts::of(Language::French);
    let megabytes = |count: u64| count * 1024 * 1024;
    let received = Received {
        bytes: megabytes(412),
        total: megabytes(976),
    };
    assert_eq!(texts.received_sizes(received), "412 Mo sur 976 Mo (42 %)");
    let nothing = Received { bytes: 0, total: 0 };
    assert_eq!(texts.received_sizes(nothing), "0 octets sur 0 octets (0 %)");
    assert_eq!(Texts::elapsed(Duration::from_secs(14)), "0:14");
    assert_eq!(Texts::elapsed(Duration::from_secs(615)), "10:15");
    let sizes = texts.base_sizes(Base::Vulnerabilities);
    assert!(sizes.starts_with("149 Mo à télécharger, 2 Go sur le disque"));
    let shortage = Shortage {
        free: 6 * GIGABYTE,
        needed: 7 * GIGABYTE,
    };
    let failure = Failure::NotEnoughSpace(shortage);
    let text = texts.failure(failure, "api.jar", 5 * GIGABYTE);
    assert!(text.contains("7 Go libres, dont 5 Go à préserver, et il en reste 6 Go"));
}
