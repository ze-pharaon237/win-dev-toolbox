//! Exporter une note ou une sélection (F-74).

use std::{fs, path::PathBuf, sync::Mutex};

use super::{
    notepad_notes_test::{restart, with_notes},
    ui::files::export_dialog::NewFile,
    *,
};

const ALT: Modifiers = Modifiers::ALT;

impl Bench {
    /// La fenêtre de Windows répond toujours ce fichier. Rend les noms proposés.
    fn answer_with(&mut self, file: Option<PathBuf>) -> Arc<Mutex<Vec<String>>> {
        let proposed = Arc::new(Mutex::new(Vec::new()));
        let seen = Arc::clone(&proposed);
        self.harness.state_mut().exports.pick = Arc::new(move |wanted: &NewFile| {
            let mut seen = seen.lock().expect("not poisoned");
            seen.push(wanted.proposed.clone());
            file.clone()
        });
        proposed
    }

    fn finish_export(&mut self) {
        self.click("Choisir l'emplacement…");
        self.wait(|tool| tool.exports.writing.is_none());
        self.harness.run_steps(3);
    }
}

// RG-366, RG-367 : les trois formats, pour la note puis la sélection.
#[test]
fn a_note_is_exported_in_each_format() {
    let folder = TestFolder::new();
    for (format, extension, whole, selected) in [
        (
            "Markdown (.md)",
            "md",
            "# a\n\n- **un**\n- deux\n",
            "- deux\n",
        ),
        ("Texte (.txt)", "txt", "a\n  - un\n  - deux\n", "deux\n"),
        ("JSON (.json)", "json", "\"accordion\"", "\"deux\""),
    ] {
        let mut bench = Bench::of("<details><summary>a</summary>\n- **un**\n- deux\n</details>\n");
        let file = folder.path().join(format!("sortie.{extension}"));
        let proposed = bench.answer_with(Some(file.clone()));
        bench.shortcut(ALT, 'S');
        assert!(!bench.has("La sélection"));
        bench.click(format);
        bench.finish_export();
        assert!(bench.has(&format!("Note exportée : sortie.{extension}")));
        let found = fs::read_to_string(&file).expect("a file");
        assert!(found.contains(whole), "{found}");
        let name = format!("Note 1.{extension}");
        assert_eq!(*proposed.lock().expect("not poisoned"), [name]);

        bench.click("Déplier : a");
        bench.put_cursor(2, 0);
        bench.press(Modifiers::SHIFT, Key::End);
        bench.click("Exporter");
        bench.click("La sélection");
        bench.click(format);
        bench.finish_export();
        let found = fs::read_to_string(&file).expect("a file");
        let selected = selected.trim_start_matches("- ");
        assert!(found.contains(selected) && !found.contains("un"), "{found}");
    }
}

// RG-368 : le dossier n'existe pas. Le message le dit, et rien ne reste.
#[test]
fn a_failed_export_leaves_nothing() {
    let folder = TestFolder::new();
    // Un fichier à la place du dossier.
    let blocked = folder.path().join("fichier");
    fs::write(&blocked, "déjà là").expect("written");
    let mut bench = Bench::of("mot\n");
    bench.answer_with(Some(blocked.join("sortie.md")));
    bench.shortcut(ALT, 'S');
    bench.finish_export();
    let failed = "La note n'a pas pu être exportée. Vérifier l'espace libre et les droits du dossier choisi, puis réessayer.";
    assert!(bench.has(failed));
    let left = fs::read_dir(folder.path()).expect("a folder").count();
    assert_eq!(left, 1);
    assert_eq!(fs::read_to_string(&blocked).expect("a file"), "déjà là");
    // Un nouvel essai, abandonné dans la fenêtre de Windows : plus aucun message.
    bench.answer_with(None);
    bench.shortcut(ALT, 'S');
    bench.finish_export();
    assert!(!bench.has(failed));
}

// RG-366 : `Échap` ne fait rien, et le clavier revient à la note.
#[test]
fn the_export_can_be_abandoned() {
    let mut bench = Bench::of("mot\n");
    let proposed = bench.answer_with(None);
    bench.shortcut(ALT, 'S');
    // Un raccourci n'agit pas derrière la fenêtre.
    bench.shortcut(ALT, 'T');
    bench.press(Modifiers::NONE, Key::Escape);
    assert!(!bench.has("Choisir l'emplacement…"));
    bench.type_text("X");
    assert_eq!(bench.body(), "Xmot\n");
    assert!(proposed.lock().expect("not poisoned").is_empty());
}

// RG-360, RG-366 : une note qui n'est pas en mémoire, avec un disque lent.
#[test]
fn a_note_is_exported_from_the_list() {
    let folder = TestFolder::new();
    drop(restart(with_notes(&folder, &["un", "deux"]), &folder));
    let is_blocked = Arc::new(AtomicBool::new(false));
    let blocked = Arc::clone(&is_blocked);
    let pause = move || {
        while blocked.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_millis(1));
        }
    };
    let mut bench = Bench::with(&folder.app_folder(), Language::French, Arc::new(pause));
    let file = folder.path().join("sortie.txt");
    bench.answer_with(Some(file.clone()));
    let place = bench.note_row("Note 1");
    bench.click_with(place, PointerButton::Secondary, Modifiers::NONE);
    // Le bouton de la barre a le même nom : celui du menu est à gauche.
    let items = bench.harness.get_all_by_label("Exporter");
    let places = items.map(|item| item.rect().center());
    let place = places.min_by(|a, b| a.x.total_cmp(&b.x)).expect("an item");
    bench.click_at(place);
    bench.click("Texte (.txt)");
    is_blocked.store(true, Ordering::Relaxed);
    bench.click("Choisir l'emplacement…");
    bench.type_text("X");
    assert!(bench.text().contains('X') && !file.exists());
    is_blocked.store(false, Ordering::Relaxed);
    bench.wait(|tool| tool.exports.writing.is_none());
    assert_eq!(fs::read_to_string(&file).expect("a file"), "un\n");
}
