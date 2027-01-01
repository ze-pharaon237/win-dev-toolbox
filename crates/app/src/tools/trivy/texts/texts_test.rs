use super::*;
use crate::tools::trivy::domain::{disk_space::Shortage, settings::GIGABYTE};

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
