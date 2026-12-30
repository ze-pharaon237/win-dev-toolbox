use super::*;
use crate::tools::notepad::domain::{
    editing::Reach,
    written_test::{lines, written},
};

const ADDRESS: &str = "https://a.test";

fn editing(body: &str, anchor: usize, cursor: usize) -> Editing {
    let mut editing = Editing::new(lines(body));
    editing.select(Selection {
        anchor: Place::new(0, anchor),
        cursor: Place::new(0, cursor),
    });
    editing
}

fn body(editing: &Editing) -> String {
    written(editing.text().lines()).trim_end().to_owned()
}

// RG-348, RG-422 : sur les mots sélectionnés, puis annulé en une fois.
#[test]
fn a_link_is_put_on_the_selected_words() {
    let mut editing = editing("voir le suivi", 5, 13);
    let here = editing.start_link().expect("a text");
    assert_eq!(
        here,
        LinkHere {
            address: String::new(),
            is_put: false,
            needs_text: false,
        }
    );
    editing.put_link("", ADDRESS);
    assert_eq!(body(&editing), "voir [le suivi](https://a.test)");
    // RG-423 : la suite n'en fait pas partie.
    editing.type_text("!");
    assert_eq!(body(&editing), "voir [le suivi](https://a.test)!");
    editing.undo();
    editing.undo();
    assert_eq!(body(&editing), "voir le suivi");
}

// RG-422 : sans sélection, avec un texte, puis sans.
#[test]
fn a_link_is_added_at_the_cursor() {
    for (text, expected) in [
        ("suivi", "a[suivi](https://a.test)b"),
        ("", "a[https://a.test](https://a.test)b"),
    ] {
        let mut editing = editing("ab", 1, 1);
        assert!(editing.start_link().expect("a text").needs_text);
        editing.put_link(text, ADDRESS);
        assert_eq!(body(&editing), expected);
    }
}

// RG-422 : le curseur dans un lien le change ou l'enlève en entier, même s'il a deux mises en forme.
#[test]
fn the_link_of_the_cursor_is_changed_or_removed() {
    for cursor in [2, 4, 7] {
        let mut editing = editing("a [le **mot**](https://b.test) b", cursor, cursor);
        // « le mot » commence à 2 et finit à 8.
        let here = editing.start_link().expect("a text");
        assert_eq!(
            (here.address.as_str(), here.is_put),
            ("https://b.test", true)
        );
        editing.put_link("", ADDRESS);
        assert_eq!(body(&editing), "a [le **mot**](https://a.test) b");
        editing.move_to(Place::new(0, cursor), false);
        editing.start_link();
        editing.remove_link();
        assert_eq!(body(&editing), "a le **mot** b");
    }
}

// Une adresse écrite telle quelle est proposée, sans rien à enlever.
#[test]
fn a_written_address_is_proposed() {
    let mut editing = editing("https://a.test ici", 3, 3);
    let here = editing.start_link().expect("a text");
    assert_eq!((here.address.as_str(), here.is_put), (ADDRESS, false));
    assert_eq!(editing.selection().end(), Place::new(0, 14));
}

#[test]
fn there_is_no_link_in_a_code_block() {
    let mut editing = editing("```\nhttps://a.test\n```", 0, 14);
    assert_eq!(editing.start_link(), None);
}

// RG-423 : au milieu d'un lien, la frappe en fait partie. À ses bords, non.
#[test]
fn typing_in_the_middle_of_a_link_extends_it() {
    for (at, expected) in [
        (0, "x[mot](https://a.test)"),
        (1, "[mxot](https://a.test)"),
        (3, "[mot](https://a.test)x"),
    ] {
        let mut editing = editing("[mot](https://a.test)", at, at);
        editing.type_text("x");
        assert_eq!(body(&editing), expected);
    }
}

// RG-327 : copié puis collé dans la note, le lien reste.
#[test]
fn a_link_is_copied_with_its_text() {
    let mut editing = editing("[mot](https://a.test)", 0, 3);
    let copied = editing.cut();
    editing.paste(copied);
    assert_eq!(body(&editing), "[mot](https://a.test)");
}

// RG-423 : le lien d'une adresse suit ce que j'y change, et disparaît si ce n'en est plus une.
#[test]
fn the_link_of_an_address_follows_it() {
    let own = |address: &str| format!("[{address}]({address})");
    let mut editing = editing(&own(ADDRESS), 9, 9);
    editing.type_text("b");
    assert_eq!(body(&editing), own("https://ab.test"));
    editing.move_to(Place::new(0, 15), false);
    editing.erase(Reach::PreviousLetter);
    assert_eq!(body(&editing), own("https://ab.tes"));
    // Allongée après l'espace, puis finie à nouveau.
    editing.type_text("t/page ");
    assert_eq!(body(&editing), own("https://ab.test/page"));
    editing.move_to(Place::new(0, 0), false);
    editing.erase(Reach::NextLetter);
    assert_eq!(body(&editing), "ttps://ab.test/page");

    // Un lien qui a son propre texte garde son adresse.
    let mut editing = self::editing("[mot](https://a.test) https://a.test", 1, 1);
    editing.type_text("x");
    assert_eq!(body(&editing), "[mxot](https://a.test) https://a.test");
}

// RG-423 : sans la ponctuation, sans rien changer d'autre, et pas dans du code.
#[test]
fn only_the_typed_word_becomes_a_link() {
    for (typed, expected) in [
        ("(https://a.test). ", "([https://a.test](https://a.test)). "),
        ("https://b.test  ", "[https://b.test](https://b.test)  "),
        ("mot ", "mot "),
        ("`https://a.test` ", "`https://a.test` "),
    ] {
        let mut editing = editing("https://z.test ", 15, 15);
        editing.type_text(typed);
        let expected = format!("https://z.test {expected}");
        assert_eq!(body(&editing), expected.trim_end());
    }
}
