//! Ouvrir un fichier `.md` ou `.txt`, en copie ou sur place (F-78, ADR 0044).

use std::fs;

use super::{notepad_notes_test::restart, notepad_saving_test::reopen, *};

pub(super) const COPY: &str = "Importer une copie dans les notes";
pub(super) const IN_PLACE: &str = "Modifier le fichier lui-même";

/// Un fichier dans un autre dossier que celui de l'appli.
pub(super) fn outside(folder: &TestFolder, name: &str, text: impl AsRef<[u8]>) -> PathBuf {
    let path = folder.path().join(name);
    fs::write(&path, text).expect("a file");
    path
}

impl Bench {
    /// La fenêtre de Windows répond ce fichier.
    pub(super) fn pick(&mut self, file: &Path) {
        let file = file.to_owned();
        self.harness.state_mut().opens.pick = Arc::new(move |_: &str| Some(file.clone()));
        self.click("Ouvrir un fichier .md, .txt ou .ngbmd");
        self.wait(|tool| tool.opens.picking.is_none());
        self.harness.run_steps(3);
    }

    pub(super) fn open_as(&mut self, file: &Path, choice: &str) {
        self.pick(file);
        self.click(choice);
        self.click("Ouvrir");
        self.wait(|tool| tool.reading.is_empty() && tool.opens.asked.is_none());
        self.harness.run_steps(4);
    }

    fn save_all(&mut self) {
        assert_eq!(self.close(), (None, true));
    }
}

// RG-443, RG-444 : une copie mise en forme, au nom du fichier. L'original ne change jamais.
#[test]
fn a_copy_leaves_the_file_as_it_is() {
    let (folder, elsewhere) = (TestFolder::new(), TestFolder::new());
    let source = "# Un\r\n\r\n* __deux__\r\n";
    let file = outside(&elsewhere, "projet.md", source);
    let mut bench = reopen(&folder);
    bench.open_as(&file, COPY);
    assert_eq!(bench.shown_name().as_deref(), Some("projet"));
    assert_eq!(bench.body(), "<s:h1>Un</s>\n\n- **deux**\n\n");
    bench.type_text("X");
    let mut bench = restart(bench, &folder);
    assert!(bench.body().contains('X'));
    assert_eq!(fs::read_to_string(&file).expect("a file"), source);
}

// RG-445 : enregistré tout seul, au même endroit, et retrouvé à l'ouverture suivante.
#[test]
fn a_file_is_changed_in_place() {
    let (folder, elsewhere) = (TestFolder::new(), TestFolder::new());
    let source = "# Un\r\n\r\n* __deux__\r\n+ trois\r\n";
    let file = outside(&elsewhere, "projet.md", source);
    let mut bench = reopen(&folder);
    bench.open_as(&file, IN_PLACE);
    assert_eq!(bench.shown_name().as_deref(), Some("projet.md"));
    bench.put_cursor(3, 5);
    bench.type_text("X");
    let bench = restart(bench, &folder);
    let expected = source.replace("trois", "troisX");
    assert_eq!(fs::read_to_string(&file).expect("a file"), expected);
    assert_eq!(bench.shown_name().as_deref(), Some("projet.md"));
    // Rien n'en reste dans le dossier des notes, à part son chemin.
    let notes = fs::read_dir(folder.path().join("session/notes")).expect("a folder");
    let names = notes.map(|entry| entry.expect("an entry").file_name());
    assert!(
        names
            .into_iter()
            .all(|name| !name.to_string_lossy().ends_with(".ngbmd"))
    );

    // RG-443 : déjà ouvert, il s'affiche sans question.
    let mut bench = bench;
    bench.click("Nouvelle note");
    bench.pick(&file);
    assert!(bench.harness.state().opens.asked.is_none());
    assert_eq!(bench.shown_name().as_deref(), Some("projet.md"));
    assert_eq!(bench.list().iter().count(), 2);
}

// RG-446 : ce que le format ne garde pas est grisé, au clavier aussi.
#[test]
fn only_what_the_file_keeps_is_offered() {
    let (folder, elsewhere) = (TestFolder::new(), TestFolder::new());
    for (name, allowed, refused) in [
        (
            "a.md",
            vec!["Gras", "Souligné", "Tâche"],
            vec!["Accordéon", "Aujourd'hui"],
        ),
        (
            "a.txt",
            vec!["Exporter"],
            vec!["Gras", "Tâche", "Accordéon", "Bloc de code"],
        ),
    ] {
        let file = outside(&elsewhere, name, "un\n");
        let mut bench = reopen(&folder);
        bench.open_as(&file, IN_PLACE);
        let is_enabled = |bench: &Bench, name: &str| {
            let mut found = bench.harness.query_all_by_label(name);
            let button = found.find(|node| node.accesskit_node().role() == Role::Button);
            !button.expect(name).accesskit_node().is_disabled()
        };
        for button in allowed {
            assert!(is_enabled(&bench, button), "{name} {button}");
        }
        for button in refused {
            assert!(!is_enabled(&bench, button), "{name} {button}");
        }
        bench.shortcut(Modifiers::ALT, 'O');
        bench.shortcut(Modifiers::ALT, 'J');
        bench.save_all();
        assert_eq!(fs::read_to_string(&file).expect("a file"), "un\n");
    }
}

// RG-446 : un `.txt` n'interprète rien.
#[test]
fn a_text_file_stays_plain() {
    let (folder, elsewhere) = (TestFolder::new(), TestFolder::new());
    let file = outside(&elsewhere, "a.txt", "un\n\tdeux");
    let mut bench = reopen(&folder);
    bench.open_as(&file, IN_PLACE);
    bench.put_cursor(0, 0);
    bench.type_text("- **a** ");
    bench.save_all();
    let found = fs::read_to_string(&file).expect("a file");
    assert_eq!(found, "- **a** un\n\tdeux");
}

// RG-447 : le fichier reste où il est, avec ce que je viens de taper.
#[test]
fn a_file_leaves_the_list_but_not_the_disk() {
    let (folder, elsewhere) = (TestFolder::new(), TestFolder::new());
    let file = outside(&elsewhere, "a.md", "un");
    let mut bench = reopen(&folder);
    bench.open_as(&file, IN_PLACE);
    bench.press(CTRL, Key::End);
    bench.type_text("X");
    let row = bench.note_row("a.md");
    bench.click_with(row, PointerButton::Secondary, Modifiers::NONE);
    assert!(!bench.has("Supprimer"));
    bench.click("Retirer de la liste");
    bench
        .wait(|tool| tool.leaving.is_empty() && tool.list.as_ref().is_some_and(NoteList::is_empty));
    assert_eq!(fs::read_to_string(&file).expect("a file"), "unX");
    let bench = restart(bench, &folder);
    assert_eq!(bench.list().iter().count(), 0);
    assert!(bench.list().trash().is_empty());
}

// RG-358, RG-445 : changé ailleurs, rien n'est écrasé. L'autre version devient une note.
#[test]
fn a_file_changed_elsewhere_is_not_overwritten() {
    let (folder, elsewhere) = (TestFolder::new(), TestFolder::new());
    let file = outside(&elsewhere, "a.md", "un");
    let mut bench = reopen(&folder);
    bench.open_as(&file, IN_PLACE);
    fs::write(&file, "une autre version").expect("a file");
    bench.press(CTRL, Key::End);
    bench.type_text("X");
    bench.harness.run_steps(60);
    bench.wait(|tool| {
        tool.note
            .as_ref()
            .is_some_and(|note| note.keeping.failure().is_some())
    });
    bench.harness.run_steps(3);
    assert_eq!(
        fs::read_to_string(&file).expect("a file"),
        "une autre version"
    );
    bench.click("Conserver la version affichée");
    bench.wait(|tool| {
        tool.list
            .as_ref()
            .is_some_and(|list| list.iter().count() == 2)
    });
    bench.save_all();
    assert_eq!(fs::read_to_string(&file).expect("a file"), "unX");
    let mut bench = reopen(&folder);
    let row = bench.note_row("a");
    bench.click_at(row);
    bench.wait(|tool| tool.reading.is_empty() && tool.note.is_some());
    assert_eq!(bench.body(), "une autre version\n");
}

// RG-448 : un fichier illisible n'est ni ouvert ni modifié. Un fichier disparu reste dans la liste.
#[test]
fn a_file_that_cannot_be_read_is_left_alone() {
    let (folder, elsewhere) = (TestFolder::new(), TestFolder::new());
    let file = outside(&elsewhere, "a.txt", [0xff, 0xfe, 0]);
    let mut bench = reopen(&folder);
    let message = "Ce fichier n'est pas un texte en UTF-8. Il n'a pas été modifié.";
    for choice in [COPY, IN_PLACE] {
        bench.open_as(&file, choice);
        assert!(bench.has(message), "{choice}");
    }
    let gone = outside(&elsewhere, "b.md", "un");
    bench.open_as(&gone, IN_PLACE);
    bench.save_all();
    drop(bench);
    fs::remove_file(&gone).expect("a file");
    let mut bench = reopen(&folder);
    bench.wait(|tool| tool.reading.is_empty());
    bench.harness.run_steps(3);
    assert!(
        bench
            .has("Ce fichier n'a pas pu être lu. Il a peut-être été déplacé, supprimé ou protégé.")
    );
    assert!(!gone.exists());
}
