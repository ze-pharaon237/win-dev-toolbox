//! Sans enregistrement automatique : le bouton, la question et la copie de secours (ADR 0046).

use std::fs;

use super::{
    domain::shortcuts::HeldKey,
    notepad_notes_test::with_notes,
    notepad_open_test::{IN_PLACE, outside},
    notepad_saving_test::{file, notes, reopen, seconds},
    *,
};

const QUESTION: &str = "Enregistrer les changements ?";

/// Les deux réglages désactivés (RG-450).
fn manual(folder: &TestFolder) -> Bench {
    let mut bench = reopen(folder);
    set_manual(&mut bench);
    bench
}

fn set_manual(bench: &mut Bench) {
    let settings = &mut bench.harness.state_mut().settings;
    settings.saves_notes = false;
    settings.saves_files = false;
    bench.harness.run_steps(2);
}

/// Une note enregistrée, « un », puis changée en « un! » sans l'enregistrer.
fn with_a_change(folder: &TestFolder) -> Bench {
    let mut bench = manual(folder);
    bench.click("Nouvelle");
    bench.type_text("un");
    bench.click("Enregistrer");
    bench.settle();
    bench.type_text("!");
    bench
}

fn backup(folder: &TestFolder, id: u32) -> PathBuf {
    notes(folder).join("unsaved").join(format!("{id}.ngbmd"))
}

impl Bench {
    fn wait_for_backup(&mut self) {
        self.harness.run_steps(seconds(2.5));
        self.wait(|tool| tool.loaded().all(|note| note.keeping.is_backed_up()));
        self.harness.run_steps(2);
    }

    /// Comme l'appli : ce qui est demandé, puis ma réponse.
    fn close_with(&mut self, saves: Option<bool>) -> (Vec<String>, bool) {
        let ctx = self.harness.ctx.clone();
        let tool = self.harness.state_mut();
        tool.follow(&ctx);
        let unsaved = tool.closing(Language::French).unsaved;
        if let Some(saves) = saves {
            tool.answer_unsaved(saves);
        }
        (unsaved, tool.close(&ctx, None))
    }

    fn is_enabled(&self, name: &str) -> bool {
        !self
            .harness
            .get_by_label(name)
            .accesskit_node()
            .is_disabled()
    }
}

// RG-450, RG-451, RG-458 : le fichier attend le bouton, et la copie n'attend pas.
#[test]
fn nothing_is_saved_until_i_ask() {
    let folder = TestFolder::new();
    let mut bench = with_a_change(&folder);
    assert!(file(&folder, 1).ends_with("\nun\n"));
    assert!(bench.has(&format!("{} Non enregistré", icons::WARNING)));
    bench.wait_for_backup();
    // Changer de page n'enregistre rien non plus.
    let ctx = bench.harness.ctx.clone();
    bench.harness.state_mut().hidden(&ctx);
    bench.settle();
    assert!(file(&folder, 1).ends_with("\nun\n"));
    let copy = fs::read_to_string(backup(&folder, 1)).expect("a backup");
    assert!(copy.ends_with("\nun!\n"));

    bench.click("Enregistrer");
    bench.settle();
    assert!(file(&folder, 1).ends_with("\nun!\n"));
    assert!(!backup(&folder, 1).exists());
    assert!(!bench.is_enabled("Enregistrer"));
    assert_eq!(bench.close_with(None), (Vec::new(), true));
}

// RG-450, RG-458 : avec l'enregistrement automatique, ni bouton ni copie.
#[test]
fn automatic_saving_has_no_button_and_no_backup() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &["un"]);
    assert!(!bench.has("Enregistrer"));
    bench.harness.run_steps(seconds(2.5));
    bench.settle();
    assert!(!notes(&folder).join("unsaved").exists());
}

// RG-456 : `Ctrl` + `S`, quelle que soit la touche des raccourcis, avec ou sans enregistrement automatique.
#[test]
fn ctrl_s_always_saves() {
    for is_automatic in [false, true] {
        for key in HeldKey::ALL {
            let folder = TestFolder::new();
            let mut bench = reopen(&folder);
            let settings = &mut bench.harness.state_mut().settings;
            settings.saves_notes = is_automatic;
            settings.shortcut_key = key;
            bench.click("Nouvelle");
            bench.type_text("un");
            bench.press(CTRL, Key::S);
            bench.settle();
            assert!(file(&folder, 1).ends_with("\nun\n"), "{key:?}");
            assert!(bench.harness.state().exports.asked.is_none(), "{key:?}");
            // Rien n'est tapé dans la note, et la suite attend de nouveau.
            assert_eq!(bench.text(), "un");
            bench.press(CTRL | Modifiers::SHIFT, Key::S);
            let is_exporting = bench.harness.state().exports.asked.is_some();
            assert_eq!(is_exporting, key == HeldKey::Ctrl);
        }
    }
}

// RG-452 : la date du fichier, dans les deux cas, et aussi après avoir rouvert l'appli.
#[test]
fn the_last_save_is_dated() {
    let folder = TestFolder::new();
    let mut bench = with_a_change(&folder);
    let saved_at = bench.note().keeping.saved_at().expect("a date");
    assert!((Local::now().timestamp() - saved_at).abs() < 60);
    let text = Texts::of(Language::French).last_saved(saved_at);
    assert!(text.starts_with("Dernier enregistrement : ") && bench.has(&text));
    bench.close_with(Some(true));
    let mut bench = reopen(&folder);
    assert!(bench.note().keeping.saved_at() >= Some(saved_at));
    // Jamais enregistrée : aucune date.
    bench.click("Nouvelle");
    assert_eq!(bench.note().keeping.saved_at(), None);
}

// RG-457 : fermer un onglet demande, et « Annuler » ne change rien.
#[test]
fn closing_a_tab_asks_first() {
    for (answer, expected) in [("Enregistrer", "\nun!\n"), ("Ne pas enregistrer", "\nun\n")] {
        let folder = TestFolder::new();
        let mut bench = with_a_change(&folder);
        bench.wait_for_backup();
        bench.click("Fermer l'onglet : Note 1");
        assert!(bench.has(QUESTION));
        bench.click("Annuler");
        assert_eq!(
            (bench.has(QUESTION), bench.text()),
            (false, "un!".to_owned())
        );
        bench.click("Fermer l'onglet : Note 1");
        // Le bouton des onglets porte le même nom, sous la question.
        let buttons = bench.harness.get_all_by_label(answer);
        buttons.last().expect("a button").click();
        bench.harness.run_steps(4);
        bench.wait(|tool| tool.others.is_empty());
        assert_eq!(bench.shown_name(), None, "{answer}");
        bench.wait(|tool| tool.waiting_notes().is_empty());
        assert!(file(&folder, 1).ends_with(expected), "{answer}");
        assert_eq!(bench.close_with(None), (Vec::new(), true));
        assert!(!backup(&folder, 1).exists());
    }
}

// RG-354, RG-457 : une note vide se ferme sans question. Refuser une note jamais enregistrée la retire.
#[test]
fn a_new_note_can_be_refused() {
    let folder = TestFolder::new();
    let mut bench = manual(&folder);
    bench.click("Nouvelle");
    bench.type_text("a");
    bench.press(Modifiers::NONE, Key::Backspace);
    bench.click("Fermer l'onglet : Note 1");
    assert!(!bench.has(QUESTION));
    assert!(bench.list().is_empty());
    bench.click("Nouvelle");
    bench.type_text("a");
    bench.click("Fermer l'onglet : Note 1");
    bench.click("Ne pas enregistrer");
    assert!(bench.list().is_empty());
    assert_eq!(bench.close_with(None), (Vec::new(), true));
}

// RG-457 : à la fermeture, toutes les notes concernées, et jamais de fermeture sans réponse.
#[test]
fn closing_the_app_names_every_note() {
    for saves in [true, false] {
        let folder = TestFolder::new();
        let mut bench = with_a_change(&folder);
        bench.click("Nouvelle");
        bench.type_text("deux");
        let (names, is_closed) = bench.close_with(None);
        assert_eq!((names.len(), is_closed), (2, false));
        assert!(names.contains(&"Note 1".to_owned()) && names.contains(&"Note 2".to_owned()));
        assert!(bench.close_with(Some(saves)).1);
        drop(bench);
        assert!(file(&folder, 1).ends_with(if saves { "\nun!\n" } else { "\nun\n" }));
        assert_eq!(notes(&folder).join("2.ngbmd").exists(), saves);
        let bench = reopen(&folder);
        assert_eq!(bench.list().iter().count(), if saves { 2 } else { 1 });
        assert!(bench.harness.state().waiting_notes().is_empty());
    }
}

// RG-457 : « Enregistrer » a échoué. L'appli reste ouverte, puis se ferme si je renonce.
#[test]
fn a_failed_answer_keeps_the_app_open() {
    let folder = TestFolder::new();
    let mut bench = manual(&folder);
    fs::write(folder.path().join("session"), "").expect("written");
    bench.click("Nouvelle");
    bench.type_text("un");
    assert!(!bench.close_with(Some(true)).1);
    bench.harness.run_steps(3);
    assert_eq!(bench.text(), "un");
    let (names, is_closed) = bench.close_with(Some(false));
    assert_eq!((names.len(), is_closed), (1, true));
}

// RG-458 : l'appli s'arrête d'un coup. Tout revient, toujours à enregistrer.
#[test]
fn a_crash_loses_nothing() {
    let folder = TestFolder::new();
    let mut bench = with_a_change(&folder);
    bench.wait_for_backup();
    bench.click("Nouvelle");
    bench.type_text("deux");
    bench.wait_for_backup();
    bench.settle();
    drop(bench);

    let mut bench = manual(&folder);
    assert_eq!(bench.list().tabs().len(), 2);
    assert_eq!(bench.text(), "deux");
    assert!(bench.has(&format!("{} Non enregistré", icons::WARNING)));
    // RG-457 : la première n'est pas encore relue, mais elle attend aussi.
    let (names, _) = bench.close_with(None);
    assert_eq!(names.len(), 2);
    bench.click("Fermer l'onglet : Note 1");
    let buttons = bench.harness.get_all_by_label("Enregistrer");
    buttons.last().expect("a button").click();
    bench.wait(|tool| tool.waiting_notes().len() == 1);
    assert!(!bench.has(QUESTION));
    assert!(file(&folder, 1).ends_with("\nun!\n"));
    assert!(bench.close_with(Some(true)).1);
    assert!(file(&folder, 2).ends_with("\ndeux\n"));
}

// RG-450 : renommer change le nom tout de suite, sans enregistrer le texte.
#[test]
fn renaming_does_not_save_the_text() {
    let folder = TestFolder::new();
    let mut bench = with_a_change(&folder);
    let ctx = bench.harness.ctx.clone();
    let texts = Texts::of(Language::French);
    let rename = ui::notes::note_actions::NoteAction::Rename(1, "Idées".to_owned());
    bench.harness.state_mut().act_on_notes(&ctx, rename, texts);
    bench.wait_for_backup();
    let saved = file(&folder, 1);
    assert!(
        saved.contains("name: Idées\n") && saved.ends_with("\nun\n"),
        "{saved}"
    );
    assert_eq!(
        bench.close_with(Some(true)),
        (vec!["Idées".to_owned()], true)
    );
    assert!(file(&folder, 1).ends_with("\nun!\n"));
}

// RG-450 : un réglage pour les notes, un autre pour les fichiers. RG-447 : retirer un fichier demande aussi.
#[test]
fn files_have_their_own_setting() {
    let (folder, elsewhere) = (TestFolder::new(), TestFolder::new());
    let path = outside(&elsewhere, "a.md", "* un\r\n");
    let read = || fs::read_to_string(&path).expect("a file");
    let mut bench = manual(&folder);
    bench.harness.state_mut().settings.saves_notes = true;
    bench.open_as(&path, IN_PLACE);
    bench.put_cursor(0, 2);
    bench.type_text("X");
    bench.wait_for_backup();
    assert_eq!(read(), "* un\r\n");
    let row = bench.note_row("a.md");
    bench.click_with(row, PointerButton::Secondary, Modifiers::NONE);
    bench.click("Retirer de la liste");
    assert!(bench.has(QUESTION));
    let buttons = bench.harness.get_all_by_label("Enregistrer");
    buttons.last().expect("a button").click();
    bench.wait(|tool| tool.list.as_ref().is_some_and(NoteList::is_empty));
    assert_eq!(read(), "* unX\r\n");
    // Les notes, elles, s'enregistrent toutes seules.
    bench.click("Nouvelle");
    bench.type_text("un");
    assert!(!bench.has("Enregistrer"));
    assert_eq!(bench.close_with(None), (Vec::new(), true));
}

// RG-361 : supprimer ne pose pas la question, et la corbeille garde ce que je voyais.
#[test]
fn removing_keeps_what_i_typed() {
    let folder = TestFolder::new();
    let mut bench = with_a_change(&folder);
    bench.wait_for_backup();
    bench.choose(bench.note_row("Note 1"), "Supprimer");
    let removed = notes(&folder).join("trash").join("1.ngbmd");
    let content = fs::read_to_string(removed).expect("in the trash");
    assert!(content.ends_with("\nun!\n"));
    assert!(!backup(&folder, 1).exists());
}

// RG-421, RG-451 : à la taille minimale, le bouton ne cache rien.
#[test]
fn the_button_fits_beside_the_tabs() {
    let folder = TestFolder::new();
    let mut bench = with_a_change(&folder);
    for _ in 0..4 {
        bench.click("Nouvelle");
    }
    let names = ["Enregistrer", "0 à faire", "Nouvelle note"];
    let places = names.map(|name| bench.rect(name));
    for (at, place) in places.iter().enumerate() {
        assert!(place.right() <= 852.0, "{}", names[at]);
        assert!(
            places[at + 1..]
                .iter()
                .all(|other| !place.intersects(*other))
        );
    }
}
