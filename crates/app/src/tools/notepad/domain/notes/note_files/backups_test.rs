use std::sync::Arc;

use chrono::NaiveDate;

use super::*;
use crate::{
    test_bench::TestFolder,
    tools::notepad::domain::{
        notes::{note_files::Opening, outside_file::OutsideFile, trash::Kept},
        text::line::Line,
    },
};

fn note(text: &str) -> Note {
    Note {
        name: "Note 1".to_owned(),
        lines: vec![Arc::new(Line::plain(text))],
        ..Note::default()
    }
}

fn first_line(note: &Note) -> &str {
    note.lines[0].text()
}

/// L'appli rouverte : elle ne sait plus rien des fichiers.
fn reopen(folder: &TestFolder) -> (NoteFiles, Opening) {
    let files = NoteFiles::new(folder.path());
    let day = NaiveDate::from_ymd_opt(2027, 1, 1).expect("a valid date");
    let opening = files.open(day, Kept::Month);
    (files, opening)
}

// RG-458 : le fichier n'est pas touché, et la copie revient après une coupure. Enregistrer l'efface.
#[test]
fn a_backup_survives_a_crash() {
    let folder = TestFolder::new();
    let files = NoteFiles::new(folder.path());
    files.save(1, &note("avant")).expect("saved");
    files.back_up(1, &note("après")).expect("backed up");
    files
        .back_up(2, &note("jamais enregistrée"))
        .expect("backed up");

    let (files, opening) = reopen(&folder);
    let found: Vec<_> = opening
        .notes
        .iter()
        .map(|entry| (entry.id, entry.has_file))
        .collect();
    assert_eq!(found, [(1, true), (2, false)]);
    assert!(
        opening
            .notes
            .iter()
            .all(|entry| entry.has_backup && entry.bytes > 0)
    );
    let stored = files.load(1).expect("a note");
    assert!(stored.is_backup && stored.saved_at().is_some());
    assert_eq!(first_line(&stored.note), "après");
    assert_eq!(first_line(&files.read(1).expect("a note").note), "avant");
    assert_eq!(files.load(2).expect("a note").saved_at(), None);
    // « Rechercher partout », exporter et dupliquer voient la même version que moi.
    assert_eq!(
        first_line(&files.read_copy(1, Access::Usual).expect("a note")),
        "après"
    );

    for id in [1, 2] {
        files.save_backup(id).expect("saved");
        assert!(!files.load(id).expect("a note").is_backup);
    }
    assert_eq!(first_line(&files.load(1).expect("a note").note), "après");
}

// RG-358, RG-458 : le fichier a changé ailleurs depuis la copie, même appli fermée. Rien n'est écrasé.
#[test]
fn a_backup_never_overwrites_another_version() {
    let folder = TestFolder::new();
    let files = NoteFiles::new(folder.path());
    files.save(1, &note("avant")).expect("saved");
    files.back_up(1, &note("la mienne")).expect("backed up");
    let other = note_format::write(&note("une autre version")).expect("written");
    fs::write(files.path(1), other).expect("written");

    let (files, _) = reopen(&folder);
    assert_eq!(files.save_backup(1), Err(Failure::ChangedOutside));
    assert_eq!(
        files.rename(1, "b".to_owned(), false),
        Err(Failure::ChangedOutside)
    );
    let mine = files.load(1).expect("a note").note;
    assert_eq!(first_line(&mine), "la mienne");
    assert_eq!(files.save(1, &mine), Err(Failure::ChangedOutside));
    // « Utiliser le fichier » efface aussi la copie.
    assert_eq!(
        first_line(&files.take(1).expect("a note").note),
        "une autre version"
    );
    assert!(!files.load(1).expect("a note").is_backup);
}

// RG-450 : renommer n'enregistre pas le reste.
#[test]
fn renaming_leaves_the_text_waiting() {
    let folder = TestFolder::new();
    let files = NoteFiles::new(folder.path());
    files.save(1, &note("avant")).expect("saved");
    files.back_up(1, &note("après")).expect("backed up");
    files
        .back_up(2, &note("jamais enregistrée"))
        .expect("backed up");
    assert!(
        files
            .rename(1, "b".to_owned(), true)
            .expect("renamed")
            .is_some()
    );
    assert_eq!(files.rename(2, "c".to_owned(), false), Ok(None));
    let on_disk = files.read(1).expect("a note").note;
    assert_eq!(
        (on_disk.name.as_str(), first_line(&on_disk)),
        ("b", "avant")
    );
    let waiting = files.load(1).expect("a note").note;
    assert_eq!(
        (waiting.name.as_str(), first_line(&waiting)),
        ("b", "après")
    );
    assert_eq!(files.load(2).expect("a note").note.name, "c");
    // La copie part du fichier renommé : l'enregistrer ne le prend pas pour une autre version.
    files.save_backup(1).expect("saved");
}

// RG-445, RG-458 : un fichier modifié sur place garde ses lignes inchangées, et sa copie sa mise en forme.
#[test]
fn a_file_in_place_is_backed_up_too() {
    let (folder, elsewhere) = (TestFolder::new(), TestFolder::new());
    for (name, source, expected) in [
        ("a.md", "* __un__\r\n+ deux\r\n", "* __un__\r\n+ deuxX\r\n"),
        ("a.txt", "un\r\n\tdeux", "un\r\n\tdeuxX"),
    ] {
        let path = elsewhere.path().join(name);
        fs::write(&path, source).expect("written");
        let file = OutsideFile::new(&path).expect("a path");
        let files = NoteFiles::new(folder.path());
        files.follow_outside(1, &file);
        let mut note = files.load(1).expect("a file").note;
        let line = &note.lines[1];
        let changed =
            Line::plain(format!("{}X", line.text())).with(line.kind().clone(), line.level());
        note.lines[1] = Arc::new(changed);
        files.back_up(1, &note).expect("backed up");
        assert_eq!(fs::read_to_string(&path).expect("a file"), source);

        let files = NoteFiles::new(folder.path());
        files.follow_outside(1, &file);
        assert_eq!(
            files.load(1).expect("a file").note.lines,
            note.lines,
            "{name}"
        );
        files.save_backup(1).expect("saved");
        assert_eq!(fs::read_to_string(&path).expect("a file"), expected);
    }
}

// RG-361 : la corbeille garde ce que je voyais.
#[test]
fn removing_takes_the_backup() {
    let folder = TestFolder::new();
    let files = NoteFiles::new(folder.path());
    files.save(1, &note("avant")).expect("saved");
    files.back_up(1, &note("après")).expect("backed up");
    files.remove(1, None).expect("removed");
    files.restore(1).expect("restored");
    let stored = files.load(1).expect("a note");
    assert!(!stored.is_backup);
    assert_eq!(first_line(&stored.note), "après");
}

// Une copie abîmée est ignorée, jamais lue de travers. La note reste lisible.
#[test]
fn a_damaged_backup_is_ignored() {
    let folder = TestFolder::new();
    let files = NoteFiles::new(folder.path());
    files.save(1, &note("avant")).expect("saved");
    files.back_up(1, &note("après")).expect("backed up");
    for damaged in [
        "",
        "base",
        "base x\n",
        "base 1 2\nngblays",
        "base none\nabîmé",
    ] {
        fs::write(files.backup_path(1), damaged).expect("written");
        let (files, opening) = reopen(&folder);
        assert!(!opening.notes[0].has_backup, "{damaged}");
        assert_eq!(first_line(&files.load(1).expect("a note").note), "avant");
    }
    for base in [None, Stamp::of(&files.path(1)).ok()] {
        assert_eq!(read_base(&write_base(base)), Some(base));
    }
}
