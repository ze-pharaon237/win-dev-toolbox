use std::collections::BTreeSet;

use super::*;
use crate::{
    system::{user_secret::REFUSED, windows_identity::Method},
    test_bench::TestFolder,
    tools::notepad::domain::{
        notes::note_index::{Position, Tab},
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

fn text(files: &NoteFiles, id: NoteId) -> String {
    let note = files.read_copy(id, Access::Usual).expect("a readable note");
    note.lines[0].text().to_owned()
}

fn day(day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2027, 1, day).expect("a valid date")
}

fn ids_of<'a>(entries: impl IntoIterator<Item = &'a Entry>) -> BTreeSet<NoteId> {
    entries.into_iter().map(|entry| entry.id).collect()
}

// RG-350, RG-355 : la liste, sans lire le texte, et l'index tel qu'il a été écrit.
#[test]
fn every_note_is_listed_with_its_name_and_date() {
    let folder = TestFolder::new();
    let files = NoteFiles::new(folder.path());
    let opening = files.open(day(1), Kept::Month);
    assert!(opening.notes.is_empty() && opening.trash.is_empty());
    // Ouvrir n'écrit rien (RG-354).
    assert!(folder.names().is_empty());

    let saved = files.save(1, &note("bonjour")).expect("saved");
    let size = fs::metadata(files.path(1)).expect("a file").len();
    // RG-577
    assert_eq!(u64::try_from(saved.bytes), Ok(size));
    files.save(7, &note(&"é".repeat(5000))).expect("saved");
    let tab = Tab {
        id: 7,
        position: Position {
            cursor_line: 0,
            cursor_at: 3,
            top_line: 0,
        },
    };
    let index = Index {
        shown: Some(7),
        tabs: vec![tab],
        pins: vec![1],
        is_panel_hidden: true,
        order: vec![7, 1],
        is_all_folded: true,
        panel_width: Some(250),
        ..Index::default()
    };
    files.save_index(&index);
    let opening = files.open(day(1), Kept::Month);
    assert_eq!(opening.index, index);
    assert_eq!(ids_of(&opening.notes), BTreeSet::from([1, 7]));
    let first = opening.notes.iter().find(|entry| entry.id == 1);
    let expected = Entry {
        id: 1,
        name: "Note 1".to_owned(),
        modified: saved.modified,
        has_file: true,
        is_readable: true,
        bytes: saved.bytes,
        file_bytes: Some(saved.bytes),
        ..Entry::default()
    };
    assert_eq!(first, Some(&expected));
}

// L'index est refait à partir des notes s'il manque.
#[test]
fn the_notes_are_found_without_their_index() {
    let folder = TestFolder::new();
    let files = NoteFiles::new(folder.path());
    files.save(3, &note("bonjour")).expect("saved");
    fs::write(files.notes.join(INDEX), "abîmé").expect("written");
    let opening = files.open(day(1), Kept::Month);
    assert_eq!(ids_of(&opening.notes), BTreeSet::from([3]));
    assert_eq!(opening.index, Index::default());
}

// RG-355 : l'index de la version 0.19.0, qui n'avait qu'une note.
#[test]
fn the_index_of_a_single_note_gives_its_tab() {
    let old = r#"{"shown":2,"position":{"cursor_line":4,"cursor_at":1,"top_line":3}}"#;
    let index = Index::read(Some(old.as_bytes().to_vec()));
    let position = Position {
        cursor_line: 4,
        cursor_at: 1,
        top_line: 3,
    };
    assert_eq!(index.shown, Some(2));
    assert_eq!(index.tabs, [Tab { id: 2, position }]);
}

// RG-357 : ce qu'une coupure laisse derrière elle ne gêne ni la lecture, ni l'enregistrement suivant.
#[test]
fn an_interrupted_write_leaves_the_previous_version() {
    let folder = TestFolder::new();
    let files = NoteFiles::new(folder.path());
    files.save(1, &note("avant")).expect("saved");
    fs::write(&files.temporary, "ngblays-no").expect("written");
    assert_eq!(text(&files, 1), "avant");
    files.save(1, &note("après")).expect("saved");
    assert_eq!(text(&files, 1), "après");
}

// RG-358
#[test]
fn a_file_changed_outside_is_not_overwritten() {
    let folder = TestFolder::new();
    let files = NoteFiles::new(folder.path());
    files.save(1, &note("la mienne")).expect("saved");
    let outside = note_format::write(&note("celle d'ailleurs")).expect("written");
    fs::write(files.path(1), outside).expect("written");
    // Supprimer ne contourne pas la question.
    let mine = note("ma suite");
    assert_eq!(files.save(1, &mine), Err(Failure::ChangedOutside));
    assert_eq!(files.remove(1, Some(&mine)), Err(Failure::ChangedOutside));
    assert_eq!(text(&files, 1), "celle d'ailleurs");

    let other = files.move_aside(1, 2).expect("moved").expect("a file");
    assert_eq!((other.id, other.name.as_str()), (2, "Note 1"));
    files.save(1, &mine).expect("saved");
    assert_eq!(text(&files, 1), "ma suite");
    assert_eq!(text(&files, 2), "celle d'ailleurs");
}

// RG-420 : l'historique d'une note libérée ne vaut que si son fichier n'a pas bougé.
#[test]
fn a_note_read_again_says_if_it_changed() {
    let folder = TestFolder::new();
    let files = NoteFiles::new(folder.path());
    files.save(1, &note("un")).expect("saved");
    assert!(files.read(1).expect("a note").is_unchanged);
    let outside = note_format::write(&note("changée")).expect("written");
    fs::write(files.path(1), outside).expect("written");
    assert!(!files.read(1).expect("a note").is_unchanged);
    assert!(files.read(1).expect("a note").is_unchanged);
}

// RG-352 : le nom est dans le fichier.
#[test]
fn a_closed_note_is_renamed_in_its_file() {
    let folder = TestFolder::new();
    let files = NoteFiles::new(folder.path());
    files.save(1, &note("un")).expect("saved");
    files
        .rename(1, "Courses".to_owned(), false)
        .expect("renamed");
    assert_eq!(files.open(day(1), Kept::Month).notes[0].name, "Courses");
    assert_eq!(text(&files, 1), "un");
    assert_eq!(files.rename(5, "X".to_owned(), false), Err(Failure::Other));
}

// RG-359, RG-417 : jamais modifié, et dans la liste sous le nom de son fichier.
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
        let opening = files.open(day(1), Kept::Month);
        let entry = &opening.notes[0];
        assert_eq!((entry.name.as_str(), entry.is_readable), ("1.ngbmd", false));
        let problem_read = files.read(1).expect_err("unreadable");
        assert_eq!(problem_read, ReadProblem::Format(problem));
        assert!(files.rename(1, "X".to_owned(), false).is_err());
        let left = fs::read_to_string(files.path(1)).expect("still there");
        assert_eq!(left, content);
    }
}

// RG-361, RG-362 : ce qui n'était pas enregistré part aussi dans la corbeille, puis en revient.
#[test]
fn a_removed_note_can_be_restored_or_erased() {
    let folder = TestFolder::new();
    let files = NoteFiles::new(folder.path());
    files.save(1, &note("un")).expect("saved");
    files.remove(1, Some(&note("un deux"))).expect("removed");
    let opening = files.open(day(1), Kept::Month);
    assert!(opening.notes.is_empty());
    assert_eq!(opening.trash[0].entry.id, 1);
    files.restore(1).expect("restored");
    assert_eq!(text(&files, 1), "un deux");
    // Son état est toujours connu : la suite s'enregistre.
    files.save(1, &note("trois")).expect("saved");

    files.remove(1, None).expect("removed");
    files.erase(1).expect("erased");
    let opening = files.open(day(1), Kept::Month);
    assert!(opening.notes.is_empty() && opening.trash.is_empty());
    assert_eq!(files.restore(1), Err(Failure::Other));
}

// RG-362 : restaurer n'écrase jamais un fichier déposé au même endroit.
#[test]
fn restoring_never_overwrites_a_file() {
    let folder = TestFolder::new();
    let files = NoteFiles::new(folder.path());
    files.save(1, &note("un")).expect("saved");
    files.remove(1, None).expect("removed");
    fs::write(files.path(1), "déposé là").expect("written");
    assert_eq!(files.restore(1), Err(Failure::Other));
    let left = fs::read_to_string(files.path(1)).expect("still there");
    assert_eq!(left, "déposé là");
}

// RG-363 : 30 jours, pas 29. Sans date connue, le compte repart d'aujourd'hui.
#[test]
fn an_old_removed_note_is_erased() {
    let folder = TestFolder::new();
    let files = NoteFiles::new(folder.path());
    for id in 1..=4 {
        files.save(id, &note("un")).expect("saved");
        files.remove(id, None).expect("removed");
    }
    files.save_index(&Index {
        // La date de la note 4 est dans le futur : l'horloge a reculé.
        removed: BTreeMap::from([
            (1, day(1)),
            (2, day(2)),
            (4, day(31) + chrono::Days::new(9)),
        ]),
        ..Index::default()
    });
    let opening = files.open(day(31), Kept::Month);
    let left = opening.trash.iter().map(|removed| {
        let left = trash::days_left(removed.removed_on, day(31), Kept::Month);
        (removed.entry.id, left)
    });
    assert_eq!(
        left.collect::<BTreeMap<_, _>>(),
        BTreeMap::from([(2, Some(1)), (3, Some(30)), (4, Some(30))])
    );
    assert!(!files.trash_path(1).exists());
}

// RG-363, RG-431 : la durée réglée, juste avant et juste après. « Toujours » n'efface rien.
#[test]
fn the_kept_time_is_the_chosen_one() {
    let folder = TestFolder::new();
    let files = NoteFiles::new(folder.path());
    files.save(1, &note("un")).expect("saved");
    files.remove(1, None).expect("removed");
    files.save_index(&Index {
        removed: BTreeMap::from([(1, day(1))]),
        ..Index::default()
    });
    let count = |days, kept| {
        let today = day(1) + chrono::Days::new(days);
        files.open(today, kept).trash.len()
    };
    assert_eq!(count(10_000, Kept::Always), 1);
    for (kept, days) in [(Kept::Quarter, 90), (Kept::Month, 30), (Kept::Week, 7)] {
        assert_eq!(count(days - 1, kept), 1, "{kept:?}");
    }
    assert_eq!(count(7, Kept::Week), 0);
}

// La corbeille ne compte pas.
#[test]
fn the_size_of_the_notes_is_known() {
    let folder = TestFolder::new();
    let files = NoteFiles::new(folder.path());
    assert_eq!(files.measure(), (0, 0));
    for id in 1..=2 {
        files.save(id, &note("un")).expect("saved");
    }
    let (count, two) = files.measure();
    assert_eq!(count, 2);
    files.remove(1, None).expect("removed");
    let (count, one) = files.measure();
    assert_eq!((count, one * 2), (1, two));
}

// RG-357 : la raison affichée est la bonne.
#[test]
fn a_full_disk_is_recognized() {
    let full = io::Error::from(io::ErrorKind::StorageFull);
    assert_eq!(failure(&full), Failure::DiskFull);
    let denied = io::Error::from(io::ErrorKind::PermissionDenied);
    assert_eq!(failure(&denied), Failure::Other);
}

fn is_encrypted(files: &NoteFiles, id: NoteId) -> bool {
    let read = files.read_copy(id, Access::Usual).expect("a readable note");
    read.protection.is_encrypted()
}

/// Tous les fichiers de l'appli, l'un après l'autre.
fn everything(folder: &TestFolder) -> String {
    let mut found = String::new();
    let mut folders = vec![folder.path().to_owned()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).expect("a folder").flatten() {
            let path = entry.path();
            if path.is_dir() {
                folders.push(path);
            } else {
                let bytes = fs::read(path).expect("a file");
                found.push_str(&String::from_utf8_lossy(&bytes));
            }
        }
    }
    found
}

// RG-522, RG-524 : le fichier et sa copie de secours, sans enregistrer les changements, puis l'inverse.
#[test]
fn encrypting_a_closed_note_leaves_nothing_in_clear() {
    let folder = TestFolder::new();
    let files = NoteFiles::new(folder.path());
    files.save(1, &note("repere-fichier")).expect("saved");
    files
        .back_up(1, &note("repere-secours"))
        .expect("backed up");
    assert!(everything(&folder).contains("repere-"));

    files
        .protect(1, Protection::Encrypted, false, Access::Usual)
        .expect("done");
    assert!(!everything(&folder).contains("repere-"));
    let opening = files.open(day(1), Kept::Month);
    assert!(opening.notes[0].protection.is_encrypted());
    assert!(opening.notes[0].has_backup);
    assert_eq!(text(&files, 1), "repere-secours");
    let stored = files.read(1).expect("a note").note;
    assert_eq!(stored.lines[0].text(), "repere-fichier");

    // Renommer garde le mode. La corbeille aussi.
    files.rename(1, "b".to_owned(), false).expect("renamed");
    assert!(is_encrypted(&files, 1));
    files.remove(1, None).expect("removed");
    assert!(!everything(&folder).contains("repere-"));
    files.restore(1).expect("restored");
    assert!(is_encrypted(&files, 1));

    files
        .protect(1, Protection::None, false, Access::Usual)
        .expect("done");
    assert!(everything(&folder).contains("repere-secours"));
    assert!(!is_encrypted(&files, 1));
}

// RG-524 : un seul des deux fichiers a changé de mode. La suite ne retourne jamais en clair.
#[test]
fn the_most_protected_of_the_two_files_wins() {
    let folder = TestFolder::new();
    let files = NoteFiles::new(folder.path());
    let secret = Note {
        protection: Protection::Encrypted,
        ..note("un")
    };
    files.save(1, &secret).expect("saved");
    files.back_up(1, &note("deux")).expect("backed up");
    let loaded = files.load(1).expect("a note").note;
    assert!(loaded.protection.is_encrypted());
    files.save_backup(1).expect("saved");
    assert!(is_encrypted(&files, 1));
}

// RG-525
#[test]
fn a_refused_encryption_changes_nothing() {
    let folder = TestFolder::new();
    let files = NoteFiles::new(folder.path());
    files.save(1, &note(REFUSED)).expect("saved");
    let before = fs::read(files.path(1)).expect("a file");
    let refused = files.protect(1, Protection::Encrypted, false, Access::Usual);
    assert_eq!(refused, Err(Failure::NotEncrypted));
    let secret = Note {
        protection: Protection::Encrypted,
        ..note(REFUSED)
    };
    assert_eq!(files.save(1, &secret), Err(Failure::NotEncrypted));
    assert_eq!(files.back_up(1, &secret), Err(Failure::NotEncrypted));
    assert_eq!(fs::read(files.path(1)).expect("a file"), before);
    assert!(files.backup(1).is_none());
}

// RG-533 : elle reste dans la liste, avec son nom, et son fichier ne change pas.
#[test]
fn an_undecipherable_note_is_kept_as_it_is() {
    let folder = TestFolder::new();
    let files = NoteFiles::new(folder.path());
    files.save(1, &note("un")).expect("saved");
    let foreign = "ngblays-note: 4\nname: Ailleurs\nencrypted: windows\n---\nYXV0cmU=\n";
    fs::write(files.path(1), foreign).expect("written");
    let opening = files.open(day(1), Kept::Month);
    assert_eq!(opening.notes[0].name, "Ailleurs");
    let problem = ReadProblem::Format(FormatError::Undecipherable);
    assert_eq!(files.load(1).expect_err("unreadable"), problem);
    assert!(files.rename(1, "b".to_owned(), false).is_err());
    assert!(
        files
            .protect(1, Protection::None, false, Access::Usual)
            .is_err()
    );
    let after = fs::read_to_string(files.path(1)).expect("a file");
    assert_eq!(after, foreign);
}

// RG-524, RG-526 à RG-528 : verrouillée, aucun chemin ne rend son texte. Rien n'est en clair, corbeille
// comprise.
#[test]
fn a_locked_note_gives_nothing() {
    let folder = TestFolder::new();
    let files = NoteFiles::new(folder.path());
    let secret = |text: &str| Note {
        protection: Protection::Hello,
        ..note(text)
    };
    files.save(1, &secret("repere-fichier")).expect("saved");
    files
        .back_up(1, &secret("repere-secours"))
        .expect("backed up");
    assert!(!everything(&folder).contains("repere-"));
    let opening = files.open(day(1), Kept::Month);
    assert_eq!(opening.notes[0].protection, Protection::Hello);

    // L'en-tête, puis seulement la partie chiffrée, disent que Windows doit me reconnaître.
    for changes_header in [false, true] {
        if changes_header {
            for path in [
                files.path(1),
                folder.path().join("session/notes/unsaved/1.ngbmd"),
            ] {
                let changed = fs::read_to_string(&path).expect("a file");
                let changed = changed.replace("encrypted: windows-pin", "encrypted: windows");
                fs::write(path, changed).expect("written");
            }
        }
        assert_eq!(
            files.load(1).expect_err("locked"),
            ReadProblem::Locked(Method::Hello)
        );
        assert_eq!(
            files.take(1).expect_err("locked"),
            ReadProblem::Locked(Method::Hello)
        );
        let copy = files.read_copy(1, Access::Usual);
        assert_eq!(
            copy.expect_err("locked"),
            ReadProblem::Locked(Method::Hello)
        );
        let copy = files
            .read_copy(1, Access::IdentityAccepted)
            .expect("a note");
        assert_eq!(copy.lines[0].text(), "repere-secours");
    }
    // Sans la copie de secours, dont l'état de départ ne correspond plus au fichier changé à la main.
    files.forget_backup(1);
    let refused = files.protect(1, Protection::None, false, Access::Usual);
    assert_eq!(refused, Err(Failure::Locked(Method::Hello)));

    files.unlock(1, 0.0);
    assert_eq!(text(&files, 1), "repere-fichier");
    files.lock(1);
    files.remove(1, None).expect("removed");
    assert!(!everything(&folder).contains("repere-"));
    files.restore(1).expect("restored");
    assert_eq!(
        files.load(1).expect_err("locked"),
        ReadProblem::Locked(Method::Hello)
    );
}
