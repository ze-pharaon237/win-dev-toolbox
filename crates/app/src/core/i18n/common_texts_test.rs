use crate::core::i18n::Language;

// RG-129
#[test]
fn a_delay_is_written_in_its_best_unit() {
    let texts = &Language::French.texts().common;
    let delays = [0, 150, 1000, 1500].map(|delay| texts.delay(delay));
    assert_eq!(delays, ["Aucun", "150 ms", "1 s", "1500 ms"]);
}
