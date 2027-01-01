use super::*;

// RG-60 : une erreur dans un des deux fichiers arrêterait l'appli à l'ouverture de l'outil.
#[test]
fn both_locale_files_are_read() {
    assert!(parse(FRENCH_SOURCE).is_ok() && parse(ENGLISH_SOURCE).is_ok());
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
    assert_eq!(french.date_value(DateValue::Invalid, at), "Date non valide");
    let english = Texts::of(Language::English);
    let expired = Validity::Expired { since: at };
    assert_eq!(english.validity(expired, at + 7200), "Expired 2 h ago");
    let current = Validity::Current { until: at };
    assert_eq!(
        french.validity(current, at - 400 * 86_400),
        "En cours, expire dans 1 an"
    );
}
