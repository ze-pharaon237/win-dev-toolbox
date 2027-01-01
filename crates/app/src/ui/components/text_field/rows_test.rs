use super::*;
use crate::test_bench::{PIECES, Random};

/// Une lettre fait un point de large, et un idéogramme deux.
fn widths() -> Widths {
    Widths {
        ctx: None,
        font: FontId::default(),
        letter: 1.0,
        is_masked: false,
        known: HashMap::from([('漢', 2.0)]),
    }
}

fn starts(text: &str, width: f32, cuts_anywhere: bool) -> Vec<usize> {
    let wrap = Wrap {
        width,
        cuts_anywhere,
    };
    Rows::new(text, wrap, &mut widths()).starts
}

// RG-631 : le texte est coupé sans en perdre un caractère.
#[test]
fn rows_cover_the_whole_text() {
    let cut = |text| starts(text, 3.0, true);
    assert_eq!(cut(""), [0]);
    assert_eq!(cut("abc"), [0]);
    assert_eq!(cut("abcd"), [0, 3]);
    assert_eq!(cut("ab\ncd\n"), [0, 3, 6]);
    // « é » prend deux octets : on compte des caractères, on coupe entre deux.
    assert_eq!(cut("éééé"), [0, 6]);
    // Un idéogramme est plus large.
    assert_eq!(cut("漢漢"), [0, 3]);
    assert_eq!(starts("abcd\ne", f32::INFINITY, false), [0, 5]);
}

// Une ligne se coupe de préférence après un espace. Celui qui dépasse ne se voit pas.
#[test]
fn a_row_ends_after_a_word() {
    let cut = |text| starts(text, 5.0, false);
    assert_eq!(cut("un deux"), [0, 3]);
    assert_eq!(cut("abcde fg"), [0, 6]);
    assert_eq!(cut("abcdefg"), [0, 5]);
    // Un retrait ne laisse pas une rangée vide devant un long mot.
    assert_eq!(cut("  abcdefg"), [0, 5]);
    assert_eq!(cut("a         b"), [0, 5, 10]);
}

// RG-631 : une très longue ligne n'est mise en page que là où elle se voit, sans couper une lettre.
#[test]
fn only_the_visible_part_of_a_long_line_is_laid_out() {
    let part = |line: &str, shown| widths().part(line, shown);
    let digits = "0123456789".repeat(1000);
    assert_eq!(part(&digits, [0.0, 80.5]), (0..82, 0.0));
    assert_eq!(part(&digits, [500.0, 580.0]), (499..582, 499.0));
    assert_eq!(part(&digits, [9990.0, 10070.0]), (9989..10000, 9989.0));
    assert_eq!(part("12", [500.0, 580.0]), (2..2, 2.0));
    // « é » prend deux octets.
    let accents = "é".repeat(1000);
    assert_eq!(part(&accents, [0.0, 10.0]), (0..24, 0.0));
    assert_eq!(part(&accents, [500.0, 580.0]), (998..1164, 499.0));
    assert_eq!(part(&accents, [990.0, 1070.0]), (1978..2000, 989.0));
    assert_eq!(part(&accents, [5000.0, 5080.0]), (2000..2000, 1000.0));
    // La place tient compte des lettres plus larges.
    assert_eq!(part(&"漢".repeat(10), [10.0, 12.0]).1, 8.0);
}

// RG-630 : après une modification, les rangées sont celles d'un calcul complet.
#[test]
fn an_edit_gives_the_same_rows_as_a_new_text() {
    let mut random = Random::new();
    for round in 0..3000 {
        let mut text: String = (0..random.below(12)).map(|_| random.text()).collect();
        let wrap = Wrap {
            width: [1.0, 4.0, 9.0, 30.0, f32::INFINITY][random.below(5)],
            cuts_anywhere: random.below(2) == 0,
        };
        let mut rows = Rows::new(&text, wrap, &mut widths());
        for _ in 0..8 {
            let [a, b] = [random.place(&text), random.place(&text)];
            let near = if random.below(3) == 0 { b } else { a };
            let part = a.min(near)..a.max(near);
            let new = match random.below(3) {
                0 => String::new(),
                1 => random.pick(&[" ", "\n", "a", "\r\n", "漢"]).to_owned(),
                _ => [random.pick(&PIECES), "mot long"].concat(),
            };
            let changed = Changed {
                start: part.start,
                removed: part.len(),
                added: new.len(),
            };
            text.replace_range(part, &new);
            assert!(rows.wait_for(changed));
            rows.refresh(&text, &mut widths());
            let whole = Rows::new(&text, wrap, &mut widths());
            assert_eq!(rows.starts, whole.starts, "{round}: {text:?} {wrap:?}");
            assert_eq!(rows.longest, whole.longest);
        }
    }
}
