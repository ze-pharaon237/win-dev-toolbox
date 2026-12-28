use super::*;

// ADR 0017 : la lecture seule coupe le texte sans en perdre un caractère.
#[test]
fn rows_cover_the_whole_text() {
    assert_eq!(cut_rows("", 3), [0]);
    assert_eq!(cut_rows("abc", 3), [0]);
    assert_eq!(cut_rows("abcd", 3), [0, 3]);
    assert_eq!(cut_rows("ab\ncd\n", 3), [0, 3, 6]);
    // « é » prend deux octets : on compte des caractères, on coupe entre deux.
    assert_eq!(cut_rows("éééé", 3), [0, 6]);
}
