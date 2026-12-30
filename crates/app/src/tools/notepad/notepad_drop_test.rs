//! Un fichier déposé dans la fenêtre (RG-453 à RG-455, ADR 0047).

use eframe::egui::{self, HoveredFile};

use super::{
    notepad_open_test::{COPY, IN_PLACE, outside},
    notepad_saving_test::reopen,
    *,
};

#[derive(Debug)]
struct FakeDrop(PathBuf);

impl egui::DroppedFile for FakeDrop {
    fn path(&self) -> &Path {
        &self.0
    }
    fn bytes(&self) -> Result<Vec<u8>, String> {
        Err("never read".to_owned())
    }
}

impl Bench {
    fn drop_files(&mut self, files: &[&Path]) {
        let files = files
            .iter()
            .map(|file| Arc::new(FakeDrop(file.to_path_buf())) as _);
        self.harness.input_mut().dropped_files = files.collect();
        self.harness.run_steps(4);
    }
}

// RG-453 : la même question qu'avec « Ouvrir », puis plus aucune s'il est déjà ouvert.
#[test]
fn a_dropped_file_opens() {
    let (folder, elsewhere) = (TestFolder::new(), TestFolder::new());
    for (name, choice, expected) in [
        ("a.md", COPY, "a"),
        ("b.TXT", IN_PLACE, "b.TXT"),
        ("c.Markdown", IN_PLACE, "c.Markdown"),
    ] {
        let file = outside(&elsewhere, name, "un\n");
        let mut bench = reopen(&folder);
        bench.drop_files(&[&file]);
        bench.click(choice);
        bench.click("Ouvrir");
        bench.wait(|tool| tool.reading.is_empty() && tool.note.is_some());
        assert_eq!(bench.shown_name().as_deref(), Some(expected));
        if choice == IN_PLACE {
            bench.click("Nouvelle");
            bench.drop_files(&[&file]);
            assert!(bench.harness.state().to_open.is_none());
            assert_eq!(bench.shown_name().as_deref(), Some(expected));
        }
    }
}

// RG-454 : le message dit pourquoi, et s'efface à l'action suivante.
#[test]
fn other_drops_are_refused() {
    let (folder, elsewhere) = (TestFolder::new(), TestFolder::new());
    let good = outside(&elsewhere, "a.md", "un");
    let image = outside(&elsewhere, "a.png", "un");
    let mut bench = reopen(&folder);
    let wrong = "Seuls les fichiers .md, .markdown et .txt s'ouvrent dans le bloc-notes.";
    for (files, message) in [
        (vec![&*good, &*image], "Dépose un seul fichier à la fois."),
        (vec![&*image], wrong),
        (vec![elsewhere.path()], wrong),
    ] {
        bench.drop_files(&files);
        assert!(bench.has(message), "{message}");
        assert!(bench.harness.state().to_open.is_none());
    }
    bench.click("Nouvelle");
    assert!(!bench.has(wrong));

    // RG-41 : rien ne pourrait être gardé.
    let mut bench = Bench::new("");
    bench.drop_files(&[&good]);
    assert!(
        bench.has(
            "Ce fichier ne peut pas être ouvert : le dossier de l'appli n'est pas modifiable."
        )
    );
}

// RG-455 : le cadre, tant que le fichier est tenu. Ni cadre ni dépôt devant une question.
#[test]
fn a_held_file_shows_where_to_drop_it() {
    let (folder, elsewhere) = (TestFolder::new(), TestFolder::new());
    let file = outside(&elsewhere, "a.md", "un");
    let mut bench = reopen(&folder);
    let hold = |bench: &mut Bench, is_held: bool| {
        let held = is_held.then(HoveredFile::default);
        bench.harness.input_mut().hovered_files = held.into_iter().collect();
        // egui mesure le cadre avant de le montrer.
        bench.harness.run_steps(2);
        bench.has("Dépose le fichier ici")
    };
    assert!(hold(&mut bench, true));
    assert!(!hold(&mut bench, false));
    bench.drop_files(&[&file]);
    assert!(bench.harness.state().to_open.is_some());
    assert!(!hold(&mut bench, true));
    let other = outside(&elsewhere, "b.md", "deux");
    bench.drop_files(&[&other]);
    assert!(bench.has("Ouvrir « a.md »"));
}
