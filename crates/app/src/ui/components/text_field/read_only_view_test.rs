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

// RG-509 : une très longue ligne n'est mise en page que là où elle se voit, sans couper une lettre.
#[test]
fn only_the_visible_part_of_a_long_line_is_laid_out() {
    let digits = "0123456789".repeat(1000);
    assert_eq!(visible_part(&digits, [0.0, 80.5]), 0..82);
    assert_eq!(visible_part(&digits, [500.0, 580.0]), 499..582);
    assert_eq!(visible_part(&digits, [9990.0, 10070.0]), 9989..10000);
    assert_eq!(visible_part("12", [500.0, 580.0]), 2..2);
    // « é » prend deux octets.
    let accents = "é".repeat(1000);
    assert_eq!(visible_part(&accents, [0.0, 10.0]), 0..24);
    assert_eq!(visible_part(&accents, [500.0, 580.0]), 998..1164);
    assert_eq!(visible_part(&accents, [990.0, 1070.0]), 1978..2000);
    assert_eq!(visible_part(&accents, [5000.0, 5080.0]), 2000..2000);
}
