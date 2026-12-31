//! Chiffrer une note et retirer son chiffrement (F-85, evol-0006).

use std::{cell::RefCell, rc::Rc};

use super::{
    notepad_notes_test::{restart, with_notes},
    notepad_saving_test::{file, notes, reopen, seconds},
    *,
};
use crate::system::user_secret::REFUSED;

const MARKER: &str = "faux-texte-repere";

impl Bench {
    fn protection(&self, id: NoteId) -> bool {
        self.list().protection(id).is_encrypted()
    }

    /// Le clic droit, puis la fenêtre des risques.
    fn encrypt(&mut self, name: &str) {
        let row = self.note_row(name);
        self.choose(row, "Chiffrer");
        assert!(self.has("Chiffrer cette note ?"));
        self.click("Chiffrer le fichier");
        self.settle();
    }

    /// Ce qui est copié hors de l'historique. `is_accepted` : la réponse de Windows.
    fn private_copies(&mut self, is_accepted: bool) -> Rc<RefCell<Vec<String>>> {
        let copies = Rc::new(RefCell::new(Vec::new()));
        let seen = Rc::clone(&copies);
        self.harness.state_mut().encryption.copy_private = Box::new(move |text| {
            seen.borrow_mut().push(text.to_owned());
            is_accepted
        });
        copies
    }
}

// RG-522, RG-539 : la fenêtre des risques d'abord. `Échap` et « Annuler » ne chiffrent rien.
#[test]
fn the_risks_are_shown_before_encrypting() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &[MARKER]);
    for cancels in [
        (|bench: &mut Bench| bench.click("Annuler")) as fn(&mut Bench),
        |bench| bench.press(Modifiers::NONE, Key::Escape),
    ] {
        let row = bench.note_row("Note 1");
        bench.choose(row, "Chiffrer");
        let texts = Texts::of(Language::French);
        for text in [
            &texts.encrypt_loss,
            &texts.encrypt_file_help,
            &texts.encrypt_with_pin_help,
        ] {
            assert!(bench.has(text));
        }
        cancels(&mut bench);
        assert!(!bench.has("Chiffrer cette note ?"));
        assert!(!bench.protection(1));
    }
}

// RG-522 à RG-524 : chiffrée tout de suite, modifiée, fermée, rouverte, puis de nouveau en clair.
#[test]
fn an_encrypted_note_is_used_as_usual() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &[MARKER]);
    bench.encrypt("Note 1");
    let mut bench = {
        assert!(bench.protection(1));
        assert!(!file(&folder, 1).contains(MARKER));
        bench.type_text(" suite");
        bench.harness.run_steps(seconds(2.5));
        bench.settle();
        assert!(!file(&folder, 1).contains(MARKER));
        restart(bench, &folder)
    };
    assert!(bench.protection(1));
    assert_eq!(bench.text(), format!("{MARKER} suite"));
    let row = bench.note_row("Note 1");
    bench.choose(row, "Retirer le chiffrement");
    assert!(!bench.protection(1));
    assert!(file(&folder, 1).contains(MARKER));
}

// RG-524 : la copie garde le mode, que l'originale soit en mémoire ou non.
#[test]
fn a_duplicate_is_encrypted_too() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &[MARKER]);
    bench.encrypt("Note 1");
    for (copy, closes_first) in [(2, false), (3, true)] {
        if closes_first {
            bench.click("Fermer l'onglet : Note 1");
            bench.settle();
        }
        let row = bench.note_row("Note 1");
        bench.choose(row, "Dupliquer");
        bench.harness.run_steps(seconds(2.5));
        bench.settle();
        assert!(bench.protection(copy));
        assert!(!file(&folder, copy).contains(MARKER));
    }
}

// RG-450, RG-524 : mes changements attendent toujours, et rien n'est en clair.
#[test]
fn encrypting_does_not_save_what_waits() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &["avant"]);
    bench.harness.run_steps(seconds(2.5));
    bench.settle();
    bench.harness.state_mut().settings.saves_notes = false;
    bench.type_text(MARKER);
    bench.harness.run_steps(seconds(2.5));
    bench.wait(|tool| tool.list.as_ref().is_some_and(|list| list.has_backup(1)));
    let backup = notes(&folder).join("unsaved").join("1.ngbmd");
    let read = || std::fs::read_to_string(&backup).expect("a backup");
    assert!(read().contains(MARKER));
    bench.encrypt("Note 1");
    bench.wait(|_| !read().contains(MARKER));
    assert!(!file(&folder, 1).contains("avant"));
    assert!(bench.note().keeping.is_waiting_for_me());
}

// RG-525 : le fichier reste tel qu'il était, et la barre du bas le dit.
#[test]
fn a_refusal_is_told_and_nothing_is_written() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &["avant"]);
    bench.harness.run_steps(seconds(2.5));
    bench.settle();
    let before = file(&folder, 1);
    bench.paste(REFUSED);
    bench.encrypt("Note 1");
    bench.harness.run_steps(seconds(3.0));
    let failure = bench.note().keeping.failure();
    assert_eq!(failure, Some(Failure::NotEncrypted));
    assert_eq!(file(&folder, 1), before);
}

// RG-525 : la même chose pour une note fermée. Elle garde son mode.
#[test]
fn a_refusal_for_a_closed_note_is_told() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &[""]);
    bench.paste(REFUSED);
    bench.click("Fermer l'onglet : Note 1");
    bench.settle();
    bench.encrypt("Note 1");
    bench.wait(|tool| tool.encryption.is_refused);
    bench.harness.run_steps(2);
    let texts = Texts::of(Language::French);
    assert!(bench.has(&texts.encryption_refused));
    assert!(!bench.protection(1));
}

// RG-530 : « Rechercher partout » lit aussi une note chiffrée et fermée.
#[test]
fn an_encrypted_note_is_searched() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &[MARKER]);
    bench.encrypt("Note 1");
    bench.click("Fermer l'onglet : Note 1");
    bench.settle();
    bench.harness.state_mut().searches.everywhere.text = MARKER.to_owned();
    bench.harness.run_steps(3);
    bench.wait(|tool| tool.searches.everywhere.found.is_some());
    let found = bench.harness.state().searches.everywhere.found.clone();
    assert_eq!(found, Some(BTreeMap::from([(1, 1)])));
}

// RG-531 : jamais par la copie ordinaire, sauf si l'autre échoue. Une note en clair n'est pas concernée.
#[test]
fn a_copy_stays_out_of_the_history() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &[MARKER]);
    let copies = bench.private_copies(true);
    bench.press(CTRL, Key::A);
    assert_eq!(bench.copied_by(Input::Copy).as_deref(), Some(MARKER));
    assert!(copies.borrow().is_empty());

    bench.encrypt("Note 1");
    bench.press(CTRL, Key::A);
    assert_eq!(bench.copied_by(Input::Copy), None);
    assert_eq!(*copies.borrow(), [MARKER]);

    bench.private_copies(false);
    assert_eq!(bench.copied_by(Input::Copy).as_deref(), Some(MARKER));
    assert!(bench.has(&Texts::of(Language::French).ordinary_copy));
}

// RG-532
#[test]
fn the_export_window_says_the_file_is_clear() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &[MARKER]);
    let warning = &Texts::of(Language::French).export_is_clear;
    bench.shortcut(Modifiers::ALT, 'S');
    assert!(!bench.has(warning));
    bench.click("Annuler");
    bench.encrypt("Note 1");
    bench.shortcut(Modifiers::ALT, 'S');
    assert!(bench.has(warning));
}

// RG-533 : la raison est affichée, et le fichier ne change pas.
#[test]
fn an_undecipherable_note_gives_the_reason() {
    let folder = TestFolder::new();
    let foreign = "ngblays-note: 4\nname: Ailleurs\nencrypted: windows\n---\nYXV0cmU=\n";
    std::fs::create_dir_all(notes(&folder)).expect("a folder");
    std::fs::write(notes(&folder).join("1.ngbmd"), foreign).expect("written");
    let mut bench = reopen(&folder);
    let row = bench.note_row("Ailleurs");
    bench.click_at(row);
    bench.settle();
    assert!(bench.has(&Texts::of(Language::French).undecipherable_note));
    assert_eq!(bench.close(), (None, true));
    assert_eq!(file(&folder, 1), foreign);
}
