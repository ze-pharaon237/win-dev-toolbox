use super::*;

fn mark(name: &'static str, line: usize, written: &str) -> DateMark {
    DateMark {
        name,
        line,
        written: written.to_owned(),
        value: DateValue::At(0),
    }
}

// RG-73 : une bulle par ligne, à la fin de la bonne ligne.
#[test]
fn a_bubble_goes_at_the_end_of_its_line() {
    let describe = |_: DateValue| "date".to_owned();
    let text = "{\n  \"é\": 1,\n  \"exp\": 12\n}";
    let dates = [mark("exp", 3, "12")];
    let found: Vec<_> = bubbles(text, &dates, &describe)
        .into_iter()
        .map(|bubble| (bubble.text, &text[..bubble.line_end]))
        .collect();
    assert_eq!(
        found,
        [(Some("date".to_owned()), "{\n  \"é\": 1,\n  \"exp\": 12")]
    );
    // La ligne vient de changer : pas de date fausse en attendant la lecture suivante.
    let edited = text.replace("12", "3");
    assert_eq!(bubbles(&edited, &dates, &describe).len(), 0);

    let dates = [mark("iat", 1, "1"), mark("exp", 1, "2")];
    let found = bubbles("{\"iat\":1,\"exp\":2}", &dates, &describe)
        .into_iter()
        .next();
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
    let found: Vec<_> = bubbles(text, &dates, &describe);
    assert_eq!(found.len(), 2);
    assert_eq!(found[0].text, None);
    assert_eq!(found[0].problem.as_deref(), Some("problème"));
    assert!(text[found[0].line_start..].starts_with("  \"exp\""));
    assert_eq!(found[1].text.as_deref(), Some("iat : date"));
    assert_eq!(found[1].problem.as_deref(), Some("nbf : problème"));
}
