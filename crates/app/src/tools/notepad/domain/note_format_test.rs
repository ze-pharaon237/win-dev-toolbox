use super::*;
use crate::tools::notepad::domain::{
    random_test::{PIECES, Random},
    style::Formatting,
};

/// Assez pour tomber sur tous les cas, sans allonger `make check`.
const ROUNDS: usize = 20_000;

fn note(lines: impl IntoIterator<Item = Line>) -> Note {
    Note {
        name: "Journal".to_owned(),
        lines: lines.into_iter().map(Arc::new).collect(),
    }
}

fn body(written: &str) -> &str {
    let (_, body) = written.split_once("\n---\n").expect("a header");
    body
}

fn random_note(random: &mut Random) -> Note {
    let count = 1 + random.below(8);
    note((0..count).map(|_| random.line()))
}

// RG-377 : relu à l'identique, même avec les fins de ligne et la marque de début de Windows.
#[test]
fn any_text_is_read_back_unchanged() {
    let mut random = Random::new();
    for round in 0..ROUNDS {
        let note = random_note(&mut random);
        let written = write(&note);
        let windows = format!("\u{feff}{}", written.replace('\n', "\r\n"));
        for source in [&written, &windows] {
            let found = read(source.as_bytes());
            assert_eq!(found.as_ref(), Ok(&note), "round {round}:\n{written}");
        }
    }
}

// RG-359 : un fichier modifié à la main n'importe comment ne fait rien planter, et ce qui a été lu une
// fois est ensuite relu à l'identique.
#[test]
fn a_damaged_file_never_crashes() {
    let mut random = Random::new();
    for round in 0..ROUNDS {
        let mut source = write(&random_note(&mut random));
        for _ in 0..1 + random.below(5) {
            let at = random.place(&source);
            if random.below(2) == 0 {
                source.insert_str(at, random.pick(&PIECES));
            } else if at < source.len() {
                source.remove(at);
            }
        }
        if let Ok(note) = read(source.as_bytes()) {
            let again = read(write(&note).as_bytes());
            assert_eq!(again, Ok(note), "round {round}:\n{source}");
        }
    }
}

// Le fichier reste lisible : un `\` seulement là où il sert.
#[test]
fn ordinary_text_is_written_as_it_is() {
    for (text, written) in [
        ("sauver_base.sh", "sauver_base.sh"),
        ("C:\\temp", "C:\\temp"),
        ("~/dossier", "~/dossier"),
        ("a < b", "a < b"),
        ("Vec<T>", "Vec<T>"),
        ("[INFO]", "[INFO]"),
        ("2 * 3", "2 \\* 3"),
        ("- mot", "\\- mot"),
        ("- [ ] mot", "\\- [ ] mot"),
        ("  mot", "\\  mot"),
        ("<c:red>", "\\<c:red>"),
        ("</details>", "\\</details>"),
        ("```", "\\`\\`\\`"),
    ] {
        let source = write(&note([Line::plain(text)]));
        assert_eq!(body(&source), format!("{written}\n"), "{text}");
    }
}

#[test]
fn each_style_has_its_mark() {
    let color = Formatting::Color(Some(TextColor::Orange));
    let highlight = Formatting::Highlight(Some(Highlight::Yellow));
    for (formatting, written) in [
        (Formatting::Bold, "un **mot**"),
        (Formatting::Italic, "un *mot*"),
        (Formatting::Underline, "un <u>mot</u>"),
        (Formatting::Strike, "un ~~mot~~"),
        (Formatting::Code, "un `mot`"),
        (color, "un <c:orange>mot</c>"),
        (highlight, "un <m:yellow>mot</m>"),
        (Formatting::Size(Size::Title), "un <s:title>mot</s>"),
    ] {
        let mut line = Line::plain("un ");
        line.push("mot", formatting.put(Style::default()));
        assert_eq!(body(&write(&note([line]))), format!("{written}\n"));
    }
}

// RG-359 : une balise inconnue s'affiche comme du texte et reste telle quelle dans le fichier.
#[test]
fn an_unknown_tag_is_only_text() {
    let source = "ngblays-note: 1\nname: Journal\n---\n<c:violet>un</c> <img src=x>\n";
    let read_note = read(source.as_bytes()).expect("a note");
    assert_eq!(read_note.lines[0].text(), "<c:violet>un <img src=x>");
    let written = write(&read_note);
    assert!(written.contains("<c:violet>un"));
    assert!(written.contains("<img src=x>"));
}

#[test]
fn a_file_that_is_not_a_note_is_refused() {
    for source in [
        "",
        "bonjour",
        "ngblays-note: un\n---\n",
        "ngblays-note: 1\n",
    ] {
        let found = read(source.as_bytes());
        assert_eq!(found, Err(FormatError::NotANote), "{source:?}");
    }
    assert_eq!(read(&[0xff, 0xfe, 0]), Err(FormatError::NotANote));
    let newer = read(b"ngblays-note: 2\nname: a\n---\n");
    assert_eq!(newer, Err(FormatError::Newer));
}

#[test]
fn an_empty_note_has_one_line() {
    let found = read(b"ngblays-note: 1\nname: a\n---\n").expect("a note");
    assert_eq!(found.lines, vec![Arc::new(Line::default())]);
}
