use std::sync::Arc;

use super::*;
use crate::{system::folder::folder_test::TestFolder, tools::notepad::domain::line::Line};

fn note(text: &str) -> Note {
    Note {
        name: "Note 1".to_owned(),
        lines: vec![Arc::new(Line::plain(text))],
    }
}

fn text(files: &NoteFiles, id: NoteId) -> String {
    let stored = files.read(id).expect("a readable note");
    stored.note.lines[0].text().to_owned()
}

#[test]
fn a_saved_note_is_found_again_at_the_same_place() {
    let folder = TestFolder::new();
    let files = NoteFiles::new(folder.path());
    let opening = files.open();
    assert_eq!(opening.id, 1);
    assert!(opening.stored.is_none() && opening.problem.is_none());
    // Ouvrir n'écrit rien (RG-354).
    assert!(folder.names().is_empty());

    files.save(1, &note("bonjour"), None).expect("saved");
    let position = Position {
        cursor_line: 0,
        cursor_at: 3,
        top_line: 0,
    };
    files.save_position(1, position);
    let opening = files.open();
    assert_eq!(opening.position, position);
    assert_eq!(opening.stored.expect("a note").note, note("bonjour"));
}

// L'index est refait à partir des notes s'il manque.
#[test]
fn a_note_is_found_without_its_index() {
    let folder = TestFolder::new();
    let files = NoteFiles::new(folder.path());
    files.save(3, &note("bonjour"), None).expect("saved");
    fs::create_dir_all(&files.notes).expect("folder");
    fs::write(files.notes.join(INDEX), "abîmé").expect("written");
    let opening = files.open();
    assert_eq!(opening.id, 3);
    assert!(opening.stored.is_some());
}

// RG-357 : ce qu'une coupure laisse derrière elle ne gêne ni la lecture, ni l'enregistrement suivant.
#[test]
fn an_interrupted_write_leaves_the_previous_version() {
    let folder = TestFolder::new();
    let files = NoteFiles::new(folder.path());
    let stamp = files.save(1, &note("avant"), None).expect("saved");
    fs::write(&files.temporary, "ngblays-no").expect("written");
    assert_eq!(text(&files, 1), "avant");
    files.save(1, &note("après"), Some(stamp)).expect("saved");
    assert_eq!(text(&files, 1), "après");
}

// RG-358
#[test]
fn a_file_changed_outside_is_not_overwritten() {
    let folder = TestFolder::new();
    let files = NoteFiles::new(folder.path());
    let stamp = files.save(1, &note("la mienne"), None).expect("saved");
    let outside = note_format::write(&note("celle d'ailleurs"));
    fs::write(files.path(1), outside).expect("written");
    let refused = files.save(1, &note("ma suite"), Some(stamp));
    assert_eq!(refused, Err(Failure::ChangedOutside));
    assert_eq!(text(&files, 1), "celle d'ailleurs");

    files.move_aside(1).expect("moved");
    files.save(1, &note("ma suite"), None).expect("saved");
    assert_eq!(text(&files, 1), "ma suite");
    assert_eq!(text(&files, 2), "celle d'ailleurs");
}

// RG-359 : jamais modifié, et la nouvelle note prend un autre numéro.
#[test]
fn an_unreadable_file_is_left_alone() {
    for (content, problem) in [
        ("n'importe quoi", FormatError::NotANote),
        ("ngblays-note: 99\n---\n", FormatError::Newer),
    ] {
        let folder = TestFolder::new();
        let files = NoteFiles::new(folder.path());
        fs::create_dir_all(&files.notes).expect("folder");
        fs::write(files.path(1), content).expect("written");
        let opening = files.open();
        assert_eq!(opening.problem, Some(ReadProblem::Format(problem)));
        assert_eq!(opening.id, 2);
        files.save(2, &note("nouvelle"), None).expect("saved");
        let left = fs::read_to_string(files.path(1)).expect("still there");
        assert_eq!(left, content);
    }
}

// RG-357 : la raison affichée est la bonne.
#[test]
fn a_full_disk_is_recognized() {
    let full = io::Error::from(io::ErrorKind::StorageFull);
    assert_eq!(failure(&full), Failure::DiskFull);
    let denied = io::Error::from(io::ErrorKind::PermissionDenied);
    assert_eq!(failure(&denied), Failure::Other);
}
