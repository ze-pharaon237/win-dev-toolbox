use std::sync::Arc;

use chrono::NaiveDate;

use super::*;
use crate::{
    test_bench::TestFolder,
    tools::notepad::domain::{
        markdown::note_format::Note,
        notes::{
            note_files::{Opening, TRASH, UNSAVED},
            note_index::{Position, Tab},
            trash::Kept,
        },
        text::line::Line,
    },
};

fn note(text: &str) -> Note {
    Note {
        name: text.to_owned(),
        lines: vec![Arc::new(Line::plain(text))],
        ..Note::default()
    }
}

fn open(files: &NoteFiles) -> Opening {
    let day = NaiveDate::from_ymd_opt(2027, 1, 1).expect("a valid date");
    files.open(day, Kept::Month)
}

fn first_line(files: &NoteFiles, id: NoteId) -> String {
    let stored = files.load(id).expect("a readable note");
    stored.note.lines[0].text().to_owned()
}

/// Comme si l'ancienne version de l'appli avait écrit cette note.
fn make_old(folder: &std::path::Path, id: NoteId) {
    let [old, new] = ["note", "ngbmd"].map(|extension| folder.join(format!("{id}.{extension}")));
    fs::rename(new, old).expect("renamed");
}

fn found(opening: &Opening) -> Vec<(NoteId, &str)> {
    let notes = opening.notes.iter();
    let mut found: Vec<_> = notes.map(|entry| (entry.id, entry.name.as_str())).collect();
    found.sort_unstable();
    found
}

// RG-563, RG-564, RG-566 : la liste, la corbeille et les copies de secours, sans changer le contenu ni la
// date. Annoncé une seule fois.
#[test]
fn old_files_are_renamed_once() {
    let folder = TestFolder::new();
    let files = NoteFiles::new(folder.path());
    let saved_at = files.save(1, &note("un")).expect("saved");
    files.back_up(1, &note("un, la suite")).expect("backed up");
    files.save(2, &note("deux")).expect("saved");
    files.remove(2, None).expect("removed");
    files.back_up(3, &note("trois")).expect("backed up");
    let index = Index {
        shown: Some(1),
        tabs: vec![Tab {
            id: 1,
            position: Position::default(),
        }],
        pins: vec![3],
        ..Index::default()
    };
    files.save_index(&index);
    let (notes, trash) = (files.notes.clone(), files.notes.join(TRASH));
    let unsaved = files.notes.join(UNSAVED);
    for (folder, id) in [(&notes, 1), (&unsaved, 1), (&trash, 2), (&unsaved, 3)] {
        make_old(folder, id);
    }
    let before = fs::read(notes.join("1.note")).expect("a file");

    // La page Réglages compte aussi les fichiers pas encore renommés.
    assert_eq!(NoteFiles::new(folder.path()).measure().0, 1);
    let files = NoteFiles::new(folder.path());
    let opening = open(&files);
    assert!(opening.has_renamed_files);
    // RG-355, RG-415 : les onglets et les épingles aussi.
    assert_eq!(opening.index, index);
    assert_eq!(found(&opening), [(1, "un"), (3, "trois")]);
    assert_eq!(opening.trash[0].entry.id, 2);
    assert_eq!(fs::read(notes.join("1.ngbmd")).expect("a file"), before);
    for old in [
        notes.join("1.note"),
        trash.join("2.note"),
        unsaved.join("3.note"),
    ] {
        assert!(!old.exists(), "{old:?}");
    }
    let stored = files.load(1).expect("a note");
    assert_eq!(stored.saved_at, Some(saved_at));
    // RG-358 : la copie de secours part toujours du même fichier. Elle s'enregistre sans question.
    assert_eq!(stored.note.lines[0].text(), "un, la suite");
    files.save(1, &stored.note).expect("saved");

    assert!(!open(&NoteFiles::new(folder.path())).has_renamed_files);
}

// RG-565 : une ancienne version de l'appli a réutilisé les numéros. Tout est gardé.
#[test]
fn an_old_file_never_replaces_a_new_one() {
    let folder = TestFolder::new();
    let files = NoteFiles::new(folder.path());
    for (id, text) in [(1, "ancienne 1"), (2, "ancienne 2")] {
        files.save(id, &note(text)).expect("saved");
        make_old(&files.notes, id);
    }
    let files = NoteFiles::new(folder.path());
    files.save(1, &note("nouvelle 1")).expect("saved");
    // Celle-ci n'est plus que dans la corbeille.
    files.save(2, &note("nouvelle 2")).expect("saved");
    files.remove(2, None).expect("removed");

    let opening = open(&files);
    assert_eq!(
        found(&opening),
        [(1, "nouvelle 1"), (3, "ancienne 1"), (4, "ancienne 2")]
    );
    assert_eq!(opening.trash[0].entry.name, "nouvelle 2");
    assert_eq!(first_line(&files, 3), "ancienne 1");
}

// RG-565 : la note garde son ancien nom, se lit et s'enregistre, puis est renommée la fois suivante.
#[test]
fn a_file_that_cannot_be_renamed_is_still_a_note() {
    let folder = TestFolder::new();
    let files = NoteFiles::new(folder.path());
    files.save(1, &note("un")).expect("saved");
    files.back_up(1, &note("la suite")).expect("backed up");
    make_old(&files.notes, 1);
    make_old(&files.backups, 1);
    // Un dossier à la place du fichier voulu : le renommage de la copie de secours échoue.
    let obstacle = files.backups.join("1.ngbmd").join("x");
    fs::create_dir_all(&obstacle).expect("a folder");
    // Il ne compte pas comme une note.
    let files = NoteFiles::new(folder.path());
    let folders = [&files.notes, &files.backups];
    assert!(rename_all(&folders, "1.note", "1.ngbmd").is_err());
    // Le premier renommage est défait.
    assert!(files.notes.join("1.note").exists());

    files.old_names().insert(1, "1.note".to_owned());
    assert_eq!(files.ids(&files.notes), [1]);
    assert_eq!(first_line(&files, 1), "la suite");
    files.save(1, &note("la suite")).expect("saved");
    assert!(!files.notes.join("1.ngbmd").exists());

    fs::remove_dir_all(files.backups.join("1.ngbmd")).expect("removed");
    let files = NoteFiles::new(folder.path());
    let opening = open(&files);
    assert!(opening.has_renamed_files);
    assert_eq!(first_line(&files, 1), "la suite");
}
