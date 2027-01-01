use super::*;
use crate::tools::notepad::domain::text::style::{Formatting, Size};

fn bold() -> Style {
    Formatting::Bold.put(Style::default())
}

fn parts(line: &Line) -> Vec<(&str, bool)> {
    line.runs()
        .map(|(range, style)| (&line.text()[range], style.bold))
        .collect()
}

// RG-329 : exactement les caractères demandés, au milieu d'un mot, accents compris.
#[test]
fn a_style_touches_only_its_characters() {
    let line = Line::plain("déjà vu");
    let line = line.restyled(1..3, |style| Formatting::Bold.put(style));
    assert_eq!(parts(&line), [("d", false), ("é", true), ("jà vu", false)]);
    assert_eq!(line.text(), "déjà vu");
}

// Deux lignes identiques à l'écran sont égales, quel que soit le chemin pour y arriver.
#[test]
fn removing_a_style_gives_back_the_plain_line() {
    let plain = Line::plain("un mot ici");
    let styled = plain.restyled(3..6, |style| Formatting::Bold.put(style));
    assert_ne!(styled, plain);
    let back = styled.restyled(0..10, |style| Formatting::Bold.remove(style));
    assert_eq!(back, plain);

    let mut joined = styled.slice(0..4);
    joined.append(&styled.slice(4..10));
    assert_eq!(joined, styled);
}

#[test]
fn the_style_before_a_place_is_the_one_typing_continues() {
    let line = Line::plain("ab").restyled(0..1, |_| bold());
    assert!(line.style_before(0).bold);
    assert!(line.style_before(1).bold);
    assert!(!line.style_before(2).bold);
    assert_eq!(Line::default().style_before(0), Style::default());
}

// Une différence de mise en forme compte autant qu'une différence de texte.
#[test]
fn common_ends_see_text_and_style() {
    let old = Line::plain("abcdéfgh");
    assert_eq!(old.common_ends(&old), (9, 0));
    assert_eq!(old.common_ends(&Line::plain("abcXdéfgh")), (3, 6));
    // « é » et « è » partagent un octet, jamais un demi-caractère.
    assert_eq!(old.common_ends(&Line::plain("abcdèfgh")), (4, 3));
    let title = |style| Formatting::Size(Size::H1).put(style);
    let styled = old.restyled(3..4, title);
    assert_eq!(old.common_ends(&styled).0, 3);
    let longer = old.restyled(3..6, title);
    let (start, end) = styled.common_ends(&longer);
    assert!(start <= 4 && end <= 3, "{start} {end}");
}

// RG-348 : un lien suit ses caractères, et compte dans la comparaison de deux lignes.
#[test]
fn a_link_follows_its_characters() {
    let address: Address = "https://a.test".into();
    let plain = Line::plain("un mot ici");
    let linked = plain.linked(3..6, Some(&address));
    assert_ne!(linked, plain);
    assert_eq!(linked.linked(0..10, None), plain);
    assert_eq!(linked.link_at(5), Some((3..6, &address)));
    assert_eq!(linked.slice(4..10).link_at(0), Some((0..2, &address)));
    let mut joined = linked.slice(0..4);
    joined.append(&linked.slice(4..10));
    assert_eq!(joined, linked);
}
