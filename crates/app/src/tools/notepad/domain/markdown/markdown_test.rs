use super::*;

/// Tape un texte, caractère par caractère, comme le ferait l'éditeur.
fn type_all(typed: &str) -> Line {
    let mut line = Line::default();
    let mut at = 0;
    let mut style = Style::default();
    for letter in typed.chars() {
        let mut next = line.slice(0..at);
        next.push(&letter.to_string(), style);
        let place = next.text().len();
        next.append(&line.slice(at..line.text().len()));
        (line, at) = (next, place);
        if let Some(conversion) = convert(&line, at) {
            Conversion { line, at, style } = conversion;
        }
    }
    line
}

/// Le texte, puis chaque morceau mis en forme.
fn result(typed: &str) -> (String, Vec<(String, Style)>) {
    let line = type_all(typed);
    let styled = line
        .runs()
        .filter(|(_, style)| *style != Style::default())
        .map(|(range, style)| (line.text()[range].to_owned(), style))
        .collect();
    (line.text().to_owned(), styled)
}

fn with(formatting: Formatting) -> Style {
    formatting.put(Style::default())
}

// RG-390, RG-399 : chaque marque, au milieu d'une phrase. RG-403 : la suite est normale.
#[test]
fn each_mark_formats_its_text_and_disappears() {
    for (mark, formattings) in MARKS {
        let found = result(&format!("un {mark}mot é{mark} après"));
        let style = put_all(formattings, Style::default());
        let expected = vec![("mot é".to_owned(), style)];
        assert_eq!(found, ("un mot é après".to_owned(), expected), "{mark}");
    }
}

#[test]
fn a_mark_at_the_start_of_a_line_sets_its_size() {
    for (mark, formatting) in LINE_STARTS {
        let found = result(&format!("{mark}Point 3"));
        let expected = vec![("Point 3".to_owned(), with(formatting))];
        assert_eq!(found, ("Point 3".to_owned(), expected), "{mark}");
    }
}

#[test]
fn marks_can_be_nested_and_follow_punctuation() {
    let (text, styled) = result("l'**a *b* c**");
    assert_eq!(text, "l'a b c");
    let italic = Formatting::Italic.put(with(Formatting::Bold));
    let expected = [
        ("a ", with(Formatting::Bold)),
        ("b", italic),
        (" c", with(Formatting::Bold)),
    ];
    assert_eq!(
        styled,
        expected.map(|(text, style)| (text.to_owned(), style))
    );
}

// RG-391
#[test]
fn ordinary_characters_stay_as_typed() {
    for text in [
        "2 * 3 * 4",
        "a*b*c",
        "rm *.log *.txt",
        "#3",
        "un # deux",
        "####### sept",
        "** vide **",
        "~/a ~/b",
        "~un~",
        "****",
        "``",
        "a **b*",
        "nom__de__variable",
        "un_nom",
        "un_nom_long",
        "<u></u>",
        "a > b",
        "C:\\temp",
        "C:\\*.log",
    ] {
        assert_eq!(result(text), (text.to_owned(), Vec::new()));
    }
}

// Rien n'est converti dans du code déjà mis en forme.
#[test]
fn code_is_left_alone() {
    let mut line = Line::styled("a *b", with(Formatting::Code));
    line.push("*", with(Formatting::Code));
    assert_eq!(convert(&line, line.text().len()), None);
    // RG-518 : ni un titre dans un bloc de code.
    for (mark, _) in LINE_STARTS {
        let line = Line::plain(mark).with(LineKind::CODE, 0);
        assert_eq!(convert(&line, mark.len()), None, "{mark}");
    }
}

fn link(typed: &str) -> (String, Vec<(String, String)>) {
    let line = type_all(typed);
    let linked = line
        .parts()
        .filter_map(|part| Some((part.range, part.link?)));
    let linked = linked.map(|(range, link)| (line.text()[range].to_owned(), link.to_string()));
    let linked = linked.collect();
    (line.text().to_owned(), linked)
}

// RG-390 : un lien, dès la dernière parenthèse. RG-394 : `\\` l'empêche.
#[test]
fn a_typed_link_is_converted() {
    for (typed, text, shown, address) in [
        (
            "un [le mot](https://a.test) ici",
            "un le mot ici",
            "le mot",
            "https://a.test",
        ),
        (
            "[a](https://a.test/b_(c))",
            "a",
            "a",
            "https://a.test/b_(c)",
        ),
        ("([a](http://a.test))", "(a)", "a", "http://a.test"),
    ] {
        let linked = vec![(shown.to_owned(), address.to_owned())];
        assert_eq!(link(typed), (text.to_owned(), linked), "{typed}");
    }
    for typed in [
        "[a](b)",
        "[](https://a.test)",
        "[ a](https://a.test)",
        "t[a](https://a.test)",
    ] {
        assert_eq!(link(typed), (typed.to_owned(), Vec::new()), "{typed}");
    }
    let escaped = link("\\[a](https://a.test)");
    assert_eq!(escaped, ("[a](https://a.test)".to_owned(), Vec::new()));
}

// RG-424
#[test]
fn an_address_is_never_converted() {
    for typed in [
        "https://a.test/*b*",
        "voir http://a.test/__c__/~~d~~ ",
        "(https://a.test/`e`)",
    ] {
        assert_eq!(result(typed), (typed.to_owned(), Vec::new()), "{typed}");
    }
    let (text, styled) = result("**https://a.test**");
    assert_eq!((text.as_str(), styled.len()), ("https://a.test", 1));
}

// RG-394
#[test]
fn a_backslash_stops_a_mark_then_disappears() {
    assert_eq!(result("\\# 3"), ("# 3".to_owned(), Vec::new()));
    for (mark, _) in MARKS {
        let found = result(&format!("un \\{mark}mot{mark}"));
        assert_eq!(found, (format!("un {mark}mot{mark}"), Vec::new()), "{mark}");
    }
    // Ce qui a été épargné ne sert pas à la marque suivante.
    let (text, styled) = result("\\*un* et *deux*");
    assert_eq!(text, "*un* et deux");
    let expected = vec![("deux".to_owned(), with(Formatting::Italic))];
    assert_eq!(styled, expected);
}

// RG-439 : le souligné, avec ses balises. RG-394 : `\\` l'empêche.
#[test]
fn the_underline_tags_are_converted() {
    let underlined = ("mot".to_owned(), with(Formatting::Underline));
    let found = result("un <u>mot</u>");
    assert_eq!(found, ("un mot".to_owned(), vec![underlined.clone()]));
    assert_eq!(result("a<u>mot</u>").1, [underlined]);
    let found = result("un \\<u>mot</u>");
    assert_eq!(found, ("un <u>mot</u>".to_owned(), Vec::new()));
}

// RG-336 : au début d'une ligne, et seulement là. RG-394 : `\\` l'empêche.
#[test]
fn a_mark_at_the_start_of_a_line_sets_its_kind() {
    for (mark, kind) in LINE_KINDS {
        let line = type_all(&format!("{mark}mot"));
        assert_eq!((line.kind(), line.text()), (&kind, "mot"), "{mark}");
        for text in [format!("\\{mark}mot"), format!("a {mark}mot")] {
            let line = type_all(&text);
            let expected = text.trim_start_matches('\\');
            assert_eq!((line.kind(), line.text()), (&LineKind::Text, expected));
        }
    }
    let line = type_all("- [] mot");
    assert_eq!((line.kind(), line.text()), (&LineKind::TASK, "mot"));
    // Une tâche ou un titre reste ce qu'il est. RG-391 : du code aussi.
    for (kind, typed) in [(LineKind::TASK, "- "), (LineKind::CODE, "# ")] {
        let line = Line::plain(typed).with(kind, 0);
        assert_eq!(convert(&line, typed.len()), None);
    }
}

// RG-401 : la documentation cite les mêmes syntaxes que l'aide de l'outil.
#[test]
fn the_documentation_lists_every_syntax() {
    let docs = include_str!("../../../../../../../docs/syntaxe-bloc-notes.md");
    for (mark, _) in MARKS {
        let code = format!("{mark}texte{mark}");
        // Un accent grave se cite avec deux accents graves autour.
        let quoted = [format!("| `{code}` |"), format!("| `` {code} `` |")];
        assert!(quoted.iter().any(|row| docs.contains(row)), "{mark}");
    }
    assert!(docs.contains("| `<u>texte</u>` |"));
    assert!(docs.contains("| `[texte](https://…)` |"));
    let starts = LINE_STARTS.iter().map(|(mark, _)| mark);
    for mark in starts.chain(LINE_KINDS.iter().map(|(mark, _)| mark)) {
        let quoted = [
            format!("| `{mark}texte` |"),
            format!("| ```` {mark} ```` |"),
        ];
        assert!(quoted.iter().any(|row| docs.contains(row)), "{mark}");
    }
}
