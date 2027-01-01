//! Ouvrir, enregistrer et fermer (F-71).

use std::{fs, path::PathBuf};

use super::*;
use crate::system::folder::LOGS;

/// Tapé dans la note, puis cherché dans le journal.
const MARKER: &str = "faux-texte-repere";

/// L'outil tel que je l'ai laissé.
pub(super) fn reopen(folder: &TestFolder) -> Bench {
    Bench::with(&folder.app_folder(), Language::French, Arc::new(|| {}))
}

/// Avec une nouvelle note.
fn open(folder: &TestFolder) -> Bench {
    let mut bench = reopen(folder);
    bench.click("Nouvelle note");
    bench
}

pub(super) fn notes(folder: &TestFolder) -> PathBuf {
    folder.path().join("session").join("notes")
}

pub(super) fn file(folder: &TestFolder, id: u32) -> String {
    let path = notes(folder).join(format!("{id}.ngbmd"));
    fs::read_to_string(path).expect("a note file")
}

pub(super) fn seconds(count: f32) -> usize {
    (count / STEP) as usize
}

impl Bench {
    pub(super) fn wait_for_disk(&mut self) {
        self.wait(|tool| !tool.loaded().any(|note| note.keeping.is_saving()));
        self.harness.run_steps(2);
    }

    /// Comme l'appli : la question, puis la fermeture si je confirme.
    pub(super) fn close(&mut self) -> (Option<String>, bool) {
        let ctx = self.harness.ctx.clone();
        let tool = self.harness.state_mut();
        tool.follow(&ctx);
        let warning = tool.closing(Language::French).warning;
        (warning, tool.close(&ctx, None))
    }
}

// RG-354 : ouvrir l'outil sans rien écrire ne laisse aucun fichier.
#[test]
fn an_untouched_note_leaves_no_file() {
    let folder = TestFolder::new();
    let mut bench = open(&folder);
    bench.harness.run_steps(seconds(5.0));
    assert_eq!(bench.close(), (None, true));
    assert!(!notes(&folder).exists());
}

// RG-356 : deux secondes après le premier changement, sans attendre la fin de la frappe.
#[test]
fn the_note_is_saved_while_i_type() {
    let folder = TestFolder::new();
    let mut bench = open(&folder);
    bench.type_text("un");
    bench.harness.get_by_label("Enregistrement…");
    bench.harness.run_steps(seconds(1.5));
    assert!(!notes(&folder).exists());
    bench.type_text(" deux");
    bench.harness.run_steps(seconds(0.7));
    bench.wait_for_disk();
    assert!(file(&folder, 1).ends_with("\n---\nun deux\n"));
    let saved = format!("{} Enregistré", icons::CHECK);
    bench.harness.get_by_label(&saved);
}

// RG-354, RG-355 : fermer sans attendre, puis tout retrouver au même endroit.
#[test]
fn everything_is_there_after_reopening() {
    let folder = TestFolder::new();
    let mut bench = open(&folder);
    bench.paste(&"ligne\n".repeat(300));
    bench.type_text("un **mot**");
    assert_eq!(bench.close(), (None, true));
    let top = bench.note().editor.top_line();
    assert!(top > 200);
    let lines = bench.note().editing.text().lines().clone();
    drop(bench);

    let mut bench = reopen(&folder);
    assert_eq!(bench.note().editing.text().lines(), &lines);
    assert_eq!(bench.formatted(bold()), ["mot"]);
    assert_eq!(bench.note().editor.top_line(), top);
    // Le curseur aussi : la frappe continue où elle s'était arrêtée.
    bench.type_text("!");
    assert!(bench.text().ends_with("ligne\nun mot!"));
}

// RG-356 : quitter l'outil enregistre tout de suite.
#[test]
fn leaving_the_tool_saves_at_once() {
    let folder = TestFolder::new();
    let mut bench = open(&folder);
    bench.type_text("un");
    let ctx = bench.harness.ctx.clone();
    bench.harness.state_mut().hidden(&ctx);
    bench.wait_for_disk();
    assert!(file(&folder, 1).ends_with("\nun\n"));
}

// RG-357 : la note reste, un message dit pourquoi, et le changement suivant relance l'essai.
#[test]
fn a_failed_save_is_announced_and_tried_again() {
    let folder = TestFolder::new();
    let mut bench = open(&folder);
    // Un fichier à la place du dossier : rien ne peut y être écrit.
    let session = folder.path().join("session");
    fs::write(&session, "").expect("written");
    bench.type_text("un");
    bench.harness.run_steps(seconds(2.5));
    bench.wait_for_disk();
    let reason = "Non enregistré : le fichier n'a pas pu être écrit";
    bench
        .harness
        .get_by_label(&format!("{} {reason}", icons::X_CIRCLE));
    assert_eq!(bench.text(), "un");

    // Fermer demande confirmation, puis laisse faire.
    let (warning, is_closed) = bench.close();
    assert!(warning.is_some_and(|text| text.contains("pas enregistrée")));
    assert!(is_closed);

    fs::remove_file(&session).expect("removed");
    bench.type_text(" deux");
    bench.harness.run_steps(seconds(2.5));
    bench.wait_for_disk();
    assert!(file(&folder, 1).ends_with("\nun deux\n"));
    assert_eq!(bench.close(), (None, true));
}

// RG-357 : un échec découvert pendant la fermeture la refuse une première fois.
#[test]
fn closing_never_loses_a_note_without_a_warning() {
    let folder = TestFolder::new();
    let mut bench = open(&folder);
    bench.type_text("un");
    fs::write(folder.path().join("session"), "").expect("written");
    assert_eq!(bench.close(), (None, false));
    let (warning, is_closed) = bench.close();
    assert!(warning.is_some() && is_closed);
}

// RG-41 : le dossier n'est pas modifiable. RG-357 : un texte sera perdu, et c'est dit.
#[test]
fn a_read_only_folder_is_announced() {
    let mut bench = Bench::new("");
    assert_eq!(bench.close(), (None, true));
    bench.type_text("a");
    let reason = "Non enregistré : le dossier de l'application n'est pas modifiable";
    let label = format!("{} {reason}", icons::X_CIRCLE);
    bench.harness.get_by_label(&label);
    assert!(bench.close().0.is_some());
    // Un texte effacé n'est pas une perte.
    bench.press(Modifiers::NONE, Key::Backspace);
    assert_eq!(bench.close(), (None, true));
}

/// Une note enregistrée, modifiée ailleurs, puis modifiée ici.
fn with_two_versions(folder: &TestFolder) -> Bench {
    let mut bench = open(folder);
    bench.type_text("la mienne");
    bench.harness.run_steps(seconds(2.5));
    bench.wait_for_disk();
    let outside = file(folder, 1).replace("la mienne", "celle d'ailleurs");
    fs::write(notes(folder).join("1.ngbmd"), outside).expect("written");
    bench.type_text(" !");
    bench.harness.run_steps(seconds(2.5));
    bench.wait_for_disk();
    assert!(file(folder, 1).ends_with("\ncelle d'ailleurs\n"));
    bench
}

// RG-358, « Conserver la version affichée » : les deux restent.
#[test]
fn my_version_can_be_kept_beside_the_other() {
    let folder = TestFolder::new();
    let mut bench = with_two_versions(&folder);
    bench.click("Conserver la version affichée");
    bench.wait_for_disk();
    assert!(file(&folder, 1).ends_with("\nla mienne !\n"));
    assert!(file(&folder, 2).ends_with("\ncelle d'ailleurs\n"));
    let question = bench
        .harness
        .query_by_label("Conserver la version affichée");
    assert!(question.is_none());
    // Et la suite s'enregistre normalement.
    bench.type_text("?");
    assert_eq!(bench.close(), (None, true));
    assert!(file(&folder, 1).ends_with("\nla mienne !?\n"));
}

// RG-358, « Utiliser le fichier ».
#[test]
fn the_other_version_can_be_taken() {
    let folder = TestFolder::new();
    let mut bench = with_two_versions(&folder);
    assert!(bench.close().0.is_some());
    bench.click("Utiliser le fichier");
    bench.wait(|tool| tool.losses().is_empty());
    bench.harness.run_steps(2);
    assert_eq!(bench.text(), "celle d'ailleurs");
    assert!(!notes(&folder).join("2.ngbmd").exists());
}

// RG-359, RG-417 : signalé, jamais modifié, et les autres notes s'ouvrent.
#[test]
fn an_unreadable_note_is_announced_and_left_alone() {
    let folder = TestFolder::new();
    fs::create_dir_all(notes(&folder)).expect("folder");
    fs::write(notes(&folder).join("1.ngbmd"), MARKER).expect("written");
    let mut bench = reopen(&folder);
    bench.click("1.ngbmd : illisible");
    bench.wait(|tool| !tool.unreadable.is_empty());
    bench.harness.run_steps(2);
    let mut messages = bench.harness.get_all_by_role(Role::Label);
    assert!(messages.any(|label| label.value().is_some_and(|text| text.contains("illisible"))));
    drop(messages);
    bench.click("Nouvelle note");
    bench.type_text("nouvelle");
    assert_eq!(bench.close(), (None, true));
    assert_eq!(file(&folder, 1), MARKER);
    assert!(file(&folder, 2).ends_with("\nnouvelle\n"));
}

// RG-360 : un disque très lent ne bloque ni l'ouverture, ni la frappe.
#[test]
fn a_slow_disk_never_blocks_typing() {
    let folder = TestFolder::new();
    let is_blocked = Arc::new(AtomicBool::new(false));
    let blocked = Arc::clone(&is_blocked);
    let pause = move || {
        while blocked.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_millis(1));
        }
    };
    let mut bench = Bench::with(&folder.app_folder(), Language::French, Arc::new(pause));
    bench.click("Nouvelle note");
    is_blocked.store(true, Ordering::Relaxed);
    bench.type_text("un");
    bench.harness.run_steps(seconds(2.5));
    assert!(bench.note().keeping.is_saving());
    bench.type_text(" deux");
    bench.harness.run_steps(seconds(5.0));
    assert_eq!(bench.text(), "un deux");
    is_blocked.store(false, Ordering::Relaxed);
    // Ce qui a été tapé entre-temps est enregistré ensuite.
    bench.wait(|tool| !tool.note.as_ref().is_some_and(|n| n.keeping.is_unsaved()));
    assert!(file(&folder, 1).ends_with("\nun deux\n"));
}

// RG-43 : ni ce que j'écris, ni le nom de la note.
#[test]
fn the_log_never_contains_the_text() {
    let folder = TestFolder::new();
    let mut bench = open(&folder);
    bench.type_text(MARKER);
    fs::write(folder.path().join("session"), "").expect("written");
    bench.harness.run_steps(seconds(2.5));
    bench.wait_for_disk();
    let mut log = String::new();
    for entry in fs::read_dir(folder.path().join(LOGS)).expect("logs") {
        let path = entry.expect("readable entry").path();
        log += &fs::read_to_string(path).expect("readable log");
    }
    assert!(log.contains("content not saved tool=notepad"), "{log}");
    assert!(!log.contains(MARKER) && !log.contains("Note 1"));
}

// RG-564, RG-566 : mes notes d'avant, à leur place, et un message. Il ne revient pas.
#[test]
fn renamed_files_are_announced_once() {
    let folder = TestFolder::new();
    let mut bench = open(&folder);
    bench.type_text(MARKER);
    assert_eq!(bench.close(), (None, true));
    drop(bench);
    let [old, new] = ["1.note", "1.ngbmd"].map(|name| notes(&folder).join(name));
    fs::rename(&new, &old).expect("renamed");

    let announced = &Texts::of(Language::French).files_renamed;
    let mut bench = reopen(&folder);
    bench.wait(|tool| tool.note.is_some());
    bench.harness.run_steps(2);
    assert_eq!(bench.text(), MARKER);
    assert!(bench.has(announced));
    assert!(new.exists() && !old.exists());
    bench.harness.run_steps(seconds(9.0));
    assert!(!bench.has(announced));
    assert_eq!(bench.close(), (None, true));
    drop(bench);

    let mut bench = reopen(&folder);
    bench.wait(|tool| tool.note.is_some());
    bench.harness.run_steps(2);
    assert!(!bench.has(announced));
}
