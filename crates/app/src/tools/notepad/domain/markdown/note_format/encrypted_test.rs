use std::sync::Arc;

use crate::{
    system::user_secret::REFUSED,
    tools::notepad::domain::{
        markdown::note_format::{FormatError, Note, read, read_name, write},
        notes::protection::Protection,
        random_test::Random,
        text::line::Line,
    },
};

const MARKER: &str = "faux-texte-repere";

fn encrypted(text: &str) -> Note {
    Note {
        name: "Note 1".to_owned(),
        lines: vec![Arc::new(Line::plain(text))],
        protection: Protection::Encrypted,
        ..Note::default()
    }
}

// RG-523 : seul le nom est lisible, et tout est relu à l'identique, même avec les fins de ligne de Windows.
#[test]
fn an_encrypted_note_only_shows_its_name() {
    let note = encrypted(MARKER);
    let file = write(&note).expect("encrypted");
    assert!(file.starts_with("ngblays-note: 4\nname: Note 1\nencrypted: windows\n---\n"));
    assert!(!file.contains(MARKER));
    assert_eq!(read(file.as_bytes()), Ok(note.clone()));
    assert_eq!(read(file.replace('\n', "\r\n").as_bytes()), Ok(note));
    let name = read_name(file.as_bytes());
    assert_eq!(name, Ok(("Note 1".to_owned(), Protection::Encrypted)));
}

#[test]
fn any_encrypted_text_is_read_back_unchanged() {
    let mut random = Random::new();
    for round in 0..2000 {
        let count = 1 + random.below(8);
        let note = Note {
            lines: random.lines(count),
            ..encrypted("")
        };
        let file = write(&note).expect("encrypted");
        assert_eq!(read(file.as_bytes()), Ok(note), "round {round}");
    }
}

// RG-525
#[test]
fn a_refusal_writes_nothing() {
    assert_eq!(write(&encrypted(REFUSED)), None);
}

// RG-533 : un autre compte, ou un fichier abîmé. Un mode inconnu vient d'une appli plus récente.
#[test]
fn an_undecipherable_note_is_an_error() {
    let file = write(&encrypted("un")).expect("encrypted");
    let (header, _) = file.split_once("---\n").expect("a header");
    for body in ["", "%%%\n", "YXV0cmUgY29tcHRl\n"] {
        let found = read(format!("{header}---\n{body}").as_bytes());
        assert_eq!(found, Err(FormatError::Undecipherable), "{body:?}");
    }
    let newer = file.replace("encrypted: windows", "encrypted: autre");
    assert_eq!(read(newer.as_bytes()), Err(FormatError::Newer));
}
