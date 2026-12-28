use super::*;
use crate::i18n::Language;

fn options<'a>(dates: &'a [DateMark], describe: &'a dyn Fn(DateValue) -> String) -> Options<'a> {
    Options {
        id: Id::unique("field_test"),
        title: Id::unique("field_test_title"),
        title_text: "",
        read_only: false,
        texts: Texts::of(Language::French),
        limit: KILOBYTE,
        has_numbers: true,
        has_icons: true,
        dates,
        describe_date: describe,
    }
}

fn mark(name: &'static str, line: usize, written: &str) -> DateMark {
    DateMark {
        name,
        line,
        written: written.to_owned(),
        value: DateValue::At(0),
    }
}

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

#[test]
fn a_letter_position_becomes_a_byte_position() {
    assert_eq!(byte_of("aéb", 2), 3);
    assert_eq!(byte_of("aéb", 9), 4);
}

// RG-73 : une bulle par ligne, à la fin de la bonne ligne.
#[test]
fn a_bubble_goes_at_the_end_of_its_line() {
    let describe = |_: DateValue| "date".to_owned();
    let text = "{\n  \"é\": 1,\n  \"exp\": 12\n}";
    let dates = [mark("exp", 3, "12")];
    let found: Vec<_> = bubbles(text, &options(&dates, &describe))
        .map(|bubble| (bubble.text, &text[..bubble.line_end]))
        .collect();
    assert_eq!(
        found,
        [(Some("date".to_owned()), "{\n  \"é\": 1,\n  \"exp\": 12")]
    );
    // La ligne vient de changer : pas de date fausse en attendant la lecture suivante.
    let edited = text.replace("12", "3");
    assert_eq!(bubbles(&edited, &options(&dates, &describe)).count(), 0);

    let dates = [mark("iat", 1, "1"), mark("exp", 1, "2")];
    let found = bubbles("{\"iat\":1,\"exp\":2}", &options(&dates, &describe)).next();
    let text = found.and_then(|bubble| bubble.text);
    assert_eq!(text.as_deref(), Some("iat : date · exp : date"));
}

// RG-128 : une date non valable n'a pas de bulle, mais un problème sur sa ligne.
#[test]
fn an_invalid_date_is_a_problem_of_its_line() {
    let describe = |value: DateValue| match value {
        DateValue::At(_) => "date".to_owned(),
        _ => "problème".to_owned(),
    };
    let text = "{\n  \"exp\": 0,\n  \"nbf\": x, \"iat\": 1\n}";
    let invalid = |name, line, written| DateMark {
        value: DateValue::Invalid,
        ..mark(name, line, written)
    };
    let dates = [
        invalid("exp", 2, "0"),
        invalid("nbf", 3, "x"),
        mark("iat", 3, "1"),
    ];
    let found: Vec<_> = bubbles(text, &options(&dates, &describe)).collect();
    assert_eq!(found.len(), 2);
    assert_eq!(found[0].text, None);
    assert_eq!(found[0].problem.as_deref(), Some("problème"));
    assert!(text[found[0].line_start..].starts_with("  \"exp\""));
    assert_eq!(found[1].text.as_deref(), Some("iat : date"));
    assert_eq!(found[1].problem.as_deref(), Some("nbf : problème"));
}

// RG-125, RG-150 : la taille décide, jusqu'à mon choix.
#[test]
fn the_lock_follows_the_size_until_i_choose() {
    let mut field = TextField::default();
    assert!(!field.is_locked());
    field.set("a".repeat(EDIT_LIMIT + 1));
    assert!(field.is_locked());
    field.toggle_lock();
    assert!(!field.is_locked());
    field.set("a".to_owned());
    field.toggle_lock();
    assert!(field.is_locked());
    field.forget_lock();
    assert!(!field.is_locked());
}
