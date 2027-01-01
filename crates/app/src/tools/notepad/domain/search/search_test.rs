use super::*;
use crate::{core::worker::cancelled, tools::notepad::domain::written_test::lines};

fn found<'a>(text: &'a str, query: &str) -> Vec<&'a str> {
    let mut all = Vec::new();
    let query = Query::new(query).expect("a query");
    query.each_in(text, |range| {
        all.push(&text[range]);
        true
    });
    assert_eq!(query.is_in(text), !all.is_empty());
    all
}

// RG-364 : sans majuscules ni accents, des deux côtés, et le texte d'origine en entier.
#[test]
fn case_and_accents_do_not_matter() {
    for (text, query, expected) in [
        ("Été, ETE, été", "ete", vec!["Été", "ETE", "été"]),
        ("ete", "ÉTÉ", vec!["ete"]),
        // Un accent séparé, comme sur un Mac.
        ("e\u{301}te\u{301}!", "été", vec!["e\u{301}te\u{301}"]),
        ("Œuvre et cœur", "oeu", vec!["Œu", "œu"]),
        ("Straße", "STRASSE", vec!["Straße"]),
        ("l’autre et l'autre", "l'a", vec!["l’a", "l'a"]),
        ("ERROR Error", "error", vec!["ERROR", "Error"]),
        ("aaaa", "aa", vec!["aa", "aa"]),
        ("abc", "abcd", vec![]),
        ("日本語 日本", "日本", vec!["日本", "日本"]),
        ("İstanbul", "istanbul", vec!["İstanbul"]),
    ] {
        assert_eq!(found(text, query), expected, "{text} / {query}");
    }
    assert!(Query::new("").is_none());
    assert!(Query::new("\u{301}").is_none());
}

// RG-364 : partout, contenu replié et code compris. Les marques du fichier n'en font pas partie.
#[test]
fn every_line_is_searched() {
    let note = lines(
        "un **mo**t\n<details><summary>Mot</summary>\n- [ ] [le mot](https://mot.test)\n</details>\n```java\nmot\n```\n",
    );
    let query = Query::new("mot").expect("a query");
    let all = find(&note, &query, &Cancel::default()).expect("not cancelled");
    let places: Vec<_> = all
        .iter()
        .map(|each| (each.line, each.start, each.end))
        .collect();
    assert_eq!(places, [(0, 3, 6), (1, 0, 3), (2, 3, 6), (3, 0, 3)]);
}

// RG-365 : une nouvelle recherche arrête l'ancienne. RG-426 : le nombre est limité.
#[test]
fn a_search_can_be_stopped_and_is_limited() {
    let note = lines(&"aaaa\n".repeat(MOST));
    let query = Query::new("a").expect("a query");
    assert!(find(&note, &query, &cancelled()).is_err());
    let all = find(&note, &query, &Cancel::default()).expect("not cancelled");
    assert_eq!(all.len(), MOST);
}
