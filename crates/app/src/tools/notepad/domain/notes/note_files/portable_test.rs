use std::sync::Arc;

use super::*;
use crate::{
    core::{
        backup::{
            self, Choices, Owners,
            backup_test::{about, password},
        },
        backup_file::{Backup, Progress},
        restore::{self, Ending},
        worker::Cancel,
    },
    system::windows_identity::Method,
    test_bench::TestFolder,
    tools::notepad::domain::{
        markdown::note_format::Note,
        notes::note_files::{Access, NoteFiles},
        text::line::Line,
    },
};

const MARKER: &str = "faux-texte-repere";
const MODES: [Protection; 4] = [
    Protection::None,
    Protection::Encrypted,
    Protection::Hello,
    Protection::Password,
];

fn note(text: &str, protection: Protection) -> Note {
    Note {
        name: format!("Note de {} lettres", text.len()),
        lines: vec![Arc::new(Line::plain(text))],
        protection,
        ..Note::default()
    }
}

fn owners() -> Vec<Arc<dyn KeptFiles>> {
    vec![Arc::new(PortableNotes)]
}

/// Sauvegarde ce dossier, puis restaure la sauvegarde dans un autre, comme sur un nouveau PC. Dit aussi si le
/// repère attendait le lancement suivant en clair.
fn moved(from: &TestFolder, keeps_encryption: bool) -> (TestFolder, bool) {
    let (to, out) = (TestFolder::new(), TestFolder::new());
    let target = out.path().join("a.ngbbackup");
    let owners: &Owners = &owners();
    let (cancel, progress) = (Cancel::default(), Progress::default());
    let work = (&cancel, &progress);
    let survey = backup::survey(from.path(), owners, &cancel).expect("a survey");
    let secret = password("faux");
    let choices = Choices {
        password: Some(Arc::clone(&secret)),
        keeps_encryption,
    };
    let done = backup::write(&target, &survey, &choices, about(), owners, work);
    done.expect("a backup");
    let mut backup = Backup::open(&target, about().app).expect("a header");
    restore::prepare(&mut backup, Some(&*secret), to.path(), owners, work).expect("ready");
    let is_clear = everything(&to.path().join(restore::FOLDER)).contains(MARKER);
    assert_eq!(restore::finish(to.path()), Ending::Restored);
    restore::clean(to.path());
    (to, is_clear)
}

fn everything(folder: &Path) -> String {
    let mut found = String::new();
    for entry in fs::read_dir(folder).expect("a folder").flatten() {
        if entry.path().is_dir() {
            found += &everything(&entry.path());
        } else {
            let bytes = fs::read(entry.path()).expect("a file");
            found += &String::from_utf8_lossy(&bytes);
        }
    }
    found
}

// RG-767, RG-770, RG-776 : chaque note garde son texte, son nom et son mode, ou devient ordinaire.
#[test]
fn notes_move_to_another_pc() {
    let folder = TestFolder::new();
    let files = NoteFiles::new(folder.path());
    for (id, mode) in (1..).zip(MODES) {
        let text = if mode.is_encrypted() {
            MARKER
        } else {
            "ordinaire"
        };
        files.save(id, &note(text, mode)).expect("saved");
    }
    files.unlock(4, 0.0);
    files.remove(4, None).expect("in the trash");
    for keeps in [true, false] {
        let (moved, is_clear) = moved(&folder, keeps);
        // RG-776 : jamais en clair, même en attendant le lancement suivant.
        assert_eq!(is_clear, !keeps);
        let files = NoteFiles::new(moved.path());
        files.restore(4).expect("out of the trash");
        for (id, mode) in (1..).zip(MODES) {
            let read = files.read_copy(id, Access::IdentityAccepted);
            let text = if mode.is_encrypted() {
                MARKER
            } else {
                "ordinaire"
            };
            let mode = if keeps { mode } else { Protection::None };
            assert_eq!(read.expect("a note"), note(text, mode), "{mode:?}");
        }
        assert_eq!(everything(moved.path()).contains(MARKER), !keeps);
    }
}

// RG-358, RG-458 : une copie de secours repart du même fichier, et n'annonce donc aucun conflit. Un vrai
// conflit reste un conflit.
#[test]
fn an_unsaved_note_still_knows_its_file() {
    for mode in [Protection::None, Protection::Encrypted] {
        for keeps in [true, false] {
            let folder = TestFolder::new();
            let files = NoteFiles::new(folder.path());
            for id in [1, 2, 3] {
                if id != 3 {
                    files.save(id, &note("enregistré", mode)).expect("saved");
                }
                files.back_up(id, &note(MARKER, mode)).expect("backed up");
            }
            // Changé ailleurs depuis.
            let other = note("changé ailleurs, et plus long", mode);
            let other = note_format::write(&other).expect("written");
            fs::write(files.path(2), other).expect("written");

            let (moved, _) = moved(&folder, keeps);
            let files = NoteFiles::new(moved.path());
            for (id, is_saved) in [(1, true), (2, false), (3, true)] {
                let stored = files.load(id).expect("a note");
                assert!(stored.is_backup);
                assert_eq!(stored.note.lines[0].text(), MARKER);
                let saved = files.save(id, &stored.note);
                assert_eq!(saved.is_ok(), is_saved, "{id} {mode:?} {keeps}");
            }
        }
    }
}

// RG-771 : ce qu'il faut me demander, même si l'en-tête a été changé à la main (RG-528).
#[test]
fn the_method_comes_from_the_encrypted_part() {
    let folder = TestFolder::new();
    let files = NoteFiles::new(folder.path());
    files
        .save(1, &note(MARKER, Protection::Password))
        .expect("saved");
    let path = files.path(1);
    let name = "session/notes/1.ngbmd";
    let sealing = || PortableNotes.sealing(name, &path).and_then(|it| it.method);
    assert_eq!(sealing(), Some(Method::Password));
    let changed = fs::read_to_string(&path).expect("a file");
    let changed = changed.replace("encrypted: windows-password", "encrypted: windows");
    fs::write(&path, changed).expect("written");
    assert_eq!(sealing(), Some(Method::Password));
    assert_eq!(
        PortableNotes.sealing("session/notes/index.json", &path),
        None
    );
}

// Illisible ici aussi, comme après un changement de PC : copiée telle quelle, sans bloquer le reste.
#[test]
fn an_undecipherable_note_is_kept_as_it_is() {
    let folder = TestFolder::new();
    let files = NoteFiles::new(folder.path());
    let text = "ngblays-note: 4\nname: a\nencrypted: windows\n---\nYWJj\n";
    fs::create_dir_all(files.folder()).expect("created");
    fs::write(files.path(1), text).expect("written");
    let (moved, _) = moved(&folder, true);
    let path = NoteFiles::new(moved.path()).path(1);
    assert_eq!(fs::read_to_string(path).expect("a file"), text);
}
