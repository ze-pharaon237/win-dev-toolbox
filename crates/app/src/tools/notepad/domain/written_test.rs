//! Des notes écrites comme dans un fichier de note : un test se lit ainsi d'un coup d'œil.

use super::{
    markdown::note_format::{self, Note},
    text::{note_text::Lines, outline},
};

const HEADER: &str = "ngblays-note: 3\nname: a\n---\n";

pub fn lines(body: &str) -> Lines {
    let note = note_format::read(format!("{HEADER}{body}").as_bytes());
    note.expect("a valid note").lines
}

pub fn written(lines: &Lines) -> String {
    let note = Note {
        name: "a".to_owned(),
        lines: lines.clone(),
        ..Note::default()
    };
    let file = note_format::write(&note).expect("written");
    file.strip_prefix(HEADER).expect("a header").to_owned()
}

/// RG-333 : chaque ligne a un conteneur.
pub fn assert_levels(lines: &Lines) {
    let mut previous = None;
    for line in lines {
        assert!(
            line.level() <= outline::allowed_after(previous),
            "{lines:#?}"
        );
        previous = Some(line);
    }
}
