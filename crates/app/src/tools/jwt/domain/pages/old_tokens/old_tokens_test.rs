use super::*;

fn draft(token: &str) -> Draft {
    Draft {
        token: token.to_owned(),
        ..Draft::default()
    }
}

fn tokens(old: &OldTokens) -> Vec<&str> {
    old.iter().map(|old| old.draft.token.as_str()).collect()
}

// RG-130 : le plus récent en premier, et le 21e est retiré.
#[test]
fn only_the_last_twenty_are_kept() {
    let mut old = OldTokens::default();
    for number in 1..=21 {
        old.push(draft(&number.to_string()), number);
    }
    assert_eq!(old.iter().len(), 20);
    assert_eq!(old.iter().next().map(|old| old.replaced_at), Some(21));
    assert!(!tokens(&old).contains(&"1"));
    assert!(tokens(&old).contains(&"2"));
}

// RG-130 : 10 Mo en tout. Les plus anciens partent d'abord.
#[test]
fn the_oldest_leave_when_the_list_is_too_big() {
    let mut old = OldTokens::default();
    for letter in ["a", "b", "c"] {
        old.push(draft(&letter.repeat(MAX_SIZE / 2)), 0);
    }
    let first: Vec<_> = tokens(&old).iter().map(|text| &text[..1]).collect();
    assert_eq!(first, ["c", "b"]);
    old.push(draft(&"d".repeat(MAX_SIZE + 1)), 0);
    assert!(old.is_empty());
}

// RG-118, RG-130 : un ancien token repris quitte la liste. Une page vide n'y entre pas.
#[test]
fn a_token_leaves_the_list_when_taken() {
    let mut old = OldTokens::default();
    old.push(draft(" "), 0);
    assert!(old.is_empty());
    for token in ["a", "b", "b"] {
        old.push(draft(token), 0);
    }
    assert_eq!(tokens(&old), ["b", "a"]);
    assert!(old.take(1) == Some(draft("a")));
    assert!(old.take(1).is_none());
    assert_eq!(tokens(&old), ["b"]);
}

// RG-164 : la fin, sans les espaces collés avec.
#[test]
fn the_end_of_a_token_is_shown() {
    let old = |token: &str| OldToken {
        replaced_at: 0,
        draft: draft(token),
    };
    assert_eq!(old("aaaa.bbbb.0123456789\r\n").end(), "23456789");
    assert_eq!(old("é.").end(), "é.");
}

// RG-118 : « Bearer » et les espaces ne font pas un autre token.
#[test]
fn the_same_token_is_recognized() {
    assert!(is_same_token(&draft("Bearer a.b.c\n"), "a.b.c"));
    assert!(!is_same_token(&draft("a.b.c"), "a.b.d"));
    let mut edited = draft("a.b.c");
    edited.edits = Some(crate::tools::jwt::domain::pages::page::Edits::default());
    assert!(!is_same_token(&edited, "a.b.c"));
}
