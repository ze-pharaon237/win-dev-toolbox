use super::*;
use crate::core::i18n::Language;

const NOW: i64 = 1_798_458_480;

// RG-130, RG-306 : l'âge pendant un jour, puis la date et l'heure du PC.
#[test]
fn an_age_becomes_a_date_after_one_day() {
    let french = &Language::French.texts().gaps;
    let english = &Language::English.texts().gaps;
    assert_eq!(french.age(NOW, NOW), "maintenant");
    assert_eq!(french.age(NOW - 300, NOW), "il y a 5 min");
    assert_eq!(french.age(NOW - DAY + 1, NOW), "il y a 23 h");
    assert_eq!(english.age(NOW - 7200, NOW), "2 h ago");
    // L'horloge a reculé.
    assert_eq!(french.age(NOW + 300, NOW), "maintenant");
    let old = DateTime::from_timestamp(NOW - DAY, 0).expect("valid date");
    let old = old.with_timezone(&Local).format("%Y-%m-%d %H:%M");
    assert_eq!(french.age(NOW - DAY, NOW), old.to_string());
}

#[test]
fn an_age_tells_when_it_changes() {
    let changes = |age| GapTexts::age_changes_in(NOW - age, NOW);
    assert_eq!(changes(5), Some(1));
    assert_eq!(changes(90), Some(30));
    assert_eq!(changes(DAY - 1), Some(1));
    assert_eq!(changes(DAY), None);
}
