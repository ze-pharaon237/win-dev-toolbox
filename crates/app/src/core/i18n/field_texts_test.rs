use super::*;
use crate::core::i18n::Language;

#[test]
fn sizes_are_short() {
    let french = &Language::French.texts().fields;
    assert_eq!(french.size(12), "12 octets");
    assert_eq!(french.size(250 * KILOBYTE), "250 Ko");
    assert_eq!(french.size(MEGABYTE), "1 Mo");
    assert_eq!(french.size(MEGABYTE * 5 / 4), "1,2 Mo");
    assert_eq!(french.size(20 * MEGABYTE), "20 Mo");
    assert_eq!(french.size(GIGABYTE - 1), "1024 Mo");
    assert_eq!(french.size(2 * GIGABYTE), "2 Go");
    assert_eq!(french.size(GIGABYTE * 27 / 5), "5,4 Go");
    let english = &Language::English.texts().fields;
    assert_eq!(english.size(MEGABYTE * 3 / 2), "1.5 MB");
}
