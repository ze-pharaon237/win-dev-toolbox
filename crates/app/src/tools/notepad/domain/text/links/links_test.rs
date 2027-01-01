use super::*;
use crate::tools::notepad::domain::text::style::{Formatting, Style};

fn found(text: &str) -> Vec<&str> {
    let ranges = find(text, &(0..text.len())).into_iter();
    ranges.map(|range| &text[range]).collect()
}

// RG-348, RG-423 : une adresse dans une phrase, sans ce qui l'entoure.
#[test]
fn an_address_is_recognized_in_a_sentence() {
    for (text, expected) in [
        ("https://exemple.test", "https://exemple.test"),
        (
            "Voir http://exemple.test/a?b=1#c.",
            "http://exemple.test/a?b=1#c",
        ),
        ("(https://exemple.test/a)", "https://exemple.test/a"),
        (
            "https://exemple.test/a_(b), puis",
            "https://exemple.test/a_(b)",
        ),
        ("« https://exemple.test/é »", "https://exemple.test/é"),
        ("url=HTTPS://Exemple.test/a...", "HTTPS://Exemple.test/a"),
        ("[suivi](https://exemple.test)", "https://exemple.test"),
        ("<https://exemple.test>", "https://exemple.test"),
        ("https://localhost:8080/", "https://localhost:8080/"),
    ] {
        assert_eq!(found(text), [expected], "{text}");
    }
    let two = "http://a.test et https://b.test";
    assert_eq!(found(two), ["http://a.test", "https://b.test"]);
    for text in [
        "https://",
        "http://.",
        "exemple.test",
        "ftp://a.test",
        "xhttp://a.test",
        "://a",
    ] {
        assert!(found(text).is_empty(), "{text}");
    }
}

// Une adresse coupée par l'affichage reste entière, même au milieu d'une ligne très longue.
#[test]
fn a_part_of_the_line_finds_whole_addresses() {
    let text = format!(
        "{}https://exemple.test/long {}",
        "é ".repeat(9000),
        "x".repeat(9000)
    );
    let start = text.find("https").expect("an address");
    for wanted in [start..start + 1, start + 10..start + 12, 0..start + 9] {
        let found = find(&text, &wanted);
        assert_eq!(found.len(), 1);
        assert_eq!(&text[found[0].clone()], "https://exemple.test/long");
    }
    assert!(find(&text, &(0..start)).is_empty());
}

#[test]
fn only_a_web_address_can_be_put_on_a_text() {
    for text in ["https://a", "HTTP://a.test/b_(c)?d=é"] {
        assert!(is_address(text), "{text}");
    }
    let long = format!("https://{}", "a".repeat(LONGEST));
    for text in [
        "",
        "https://",
        "a.test",
        "https://a b",
        "https://a\n",
        "file:///a",
        &long,
    ] {
        assert!(!is_address(text), "{text}");
    }
}

// RG-349, RG-423 : un lien mis sur un texte l'emporte. Dans du code, il n'y en a pas.
#[test]
fn the_link_under_a_letter() {
    let address: Address = "https://a.test".into();
    let line = Line::plain("le suivi https://b.test").linked(3..8, Some(&address));
    // Une mise en forme ne le coupe pas en deux.
    let line = line.restyled(5..20, |style| Formatting::Bold.put(style));
    let at = |at| {
        line.any_link_at(at)
            .map(|link| (link.range, link.address, link.is_put))
    };
    assert_eq!(at(2), None);
    for place in 3..8 {
        assert_eq!(at(place), Some((3..8, address.clone(), true)));
    }
    assert_eq!(at(8), None);
    assert_eq!(at(9), Some((9..23, "https://b.test".into(), false)));
    assert_eq!(at(23), None);

    let code = Formatting::Code.put(Style::default());
    assert_eq!(Line::styled("https://b.test", code).any_link_at(3), None);
}
