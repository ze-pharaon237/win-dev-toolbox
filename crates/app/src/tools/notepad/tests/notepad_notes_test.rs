//! La liste des notes, les onglets, les épingles et la corbeille (F-70, F-72).

use chrono::Days;

use super::{
    super::Answer,
    notepad_saving_test::{file, notes, reopen, seconds},
    *,
};

const DAY: NaiveDate = NaiveDate::from_ymd_opt(2027, 1, 1).expect("a valid date");

/// Les notes 1, 2, etc., avec ce texte, chacune dans son onglet. La dernière est affichée.
pub(super) fn with_notes(folder: &TestFolder, texts: &[&str]) -> Bench {
    let mut bench = reopen(folder);
    for text in texts {
        bench.click("Nouvelle");
        bench.type_text(text);
    }
    bench
}

/// Fermer l'appli, puis la rouvrir.
pub(super) fn restart(mut bench: Bench, folder: &TestFolder) -> Bench {
    assert_eq!(bench.close(), (None, true));
    drop(bench);
    reopen(folder)
}

impl Bench {
    pub(super) fn list(&self) -> &NoteList {
        self.harness.state().list.as_ref().expect("a list")
    }

    fn names(&self) -> Vec<String> {
        self.list().iter().map(|entry| entry.name.clone()).collect()
    }

    fn tabs(&self) -> Vec<String> {
        let tabs = self.list().tabs().iter();
        tabs.map(|tab| self.list().name(tab.id).to_owned())
            .collect()
    }

    pub(super) fn shown_name(&self) -> Option<String> {
        let shown = self.list().shown();
        shown.map(|id| self.list().name(id).to_owned())
    }

    /// La ligne d'une note dans le panneau : son nom, puis son âge.
    pub(super) fn note_row(&self, name: &str) -> Pos2 {
        let start = format!("{name} : ");
        let mut rows = self.harness.get_all_by_role(Role::Button);
        let row = rows.find(|node| {
            let label = node.accesskit_node().label();
            let is_row = node.rect().left() < 60.0;
            is_row && label.is_some_and(|label| label.starts_with(&start))
        });
        row.expect("a row of the panel").rect().center()
    }

    fn tab(&self, name: &str) -> Pos2 {
        // Loin de la croix.
        self.rect(name).left_center() + vec2(12.0, 0.0)
    }

    fn open_from_list(&mut self, name: &str) {
        let place = self.note_row(name);
        self.click_at(place);
        self.settle();
    }

    /// Le disque a répondu, et la note est affichée.
    pub(super) fn settle(&mut self) {
        self.wait(|tool| {
            let is_reading = !tool.reading.is_empty();
            let is_removing = tool.removing.values().any(|each| !each.is_done());
            !is_reading && !is_removing && !tool.loaded().any(|note| note.keeping.is_saving())
        });
        self.harness.run_steps(4);
    }

    pub(super) fn choose(&mut self, place: Pos2, item: &str) {
        self.click_with(place, PointerButton::Secondary, Modifiers::NONE);
        self.click(item);
        self.settle();
    }

    fn double_click(&mut self, place: Pos2) {
        // Loin du clic précédent, pour ne pas en faire un triple.
        self.harness.run_steps(20);
        self.click_at(place);
        self.click_at(place);
    }

    /// Remplace un nom dans le champ ouvert par un double-clic.
    fn write_name(&mut self, name: &str) {
        self.press(CTRL, Key::A);
        self.type_text(name);
        self.press(Modifiers::NONE, Key::Enter);
        self.settle();
    }

    /// Le bouton du panneau. Le titre de la corbeille a le même nom.
    pub(super) fn click_trash(&mut self) {
        let mut buttons = self.harness.get_all_by_role(Role::Button);
        let button =
            buttons.find(|node| node.accesskit_node().label().as_deref() == Some("Corbeille"));
        let place = button.expect("a button").rect().center();
        drop(buttons);
        self.click_at(place);
    }

    fn set_day(&mut self, day: NaiveDate) {
        self.harness.state_mut().today = Arc::new(move || day);
    }
}

// RG-416 : première ouverture, puis « Aujourd'hui » crée « Journal », au bouton comme au clavier.
#[test]
fn today_creates_the_first_note() {
    for by_keyboard in [false, true] {
        let folder = TestFolder::new();
        let mut bench = reopen(&folder);
        assert!(bench.has("Créer une note, ou cliquer sur Aujourd'hui."));
        bench.set_day(DAY);
        if by_keyboard {
            bench.press(Modifiers::ALT, Key::J);
        } else {
            bench.click("Aujourd'hui");
        }
        assert_eq!(bench.tabs(), ["Journal"]);
        bench.type_text("fait");
        assert!(bench.body().contains("Vendredi 1er janvier 2027"));
        assert!(bench.body().contains("\nfait\n"));
    }
}

// RG-416 : des notes, mais aucun onglet.
#[test]
fn today_does_nothing_without_a_tab() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &["un"]);
    bench.click("Fermer l'onglet : Note 1");
    bench.settle();
    assert!(bench.has("Cliquer sur une note de la liste pour l'ouvrir."));
    assert!(!bench.has("Aujourd'hui"));
    bench.press(Modifiers::ALT, Key::J);
    assert_eq!((bench.names().len(), bench.shown_name()), (1, None));
}

// RG-350, RG-351, RG-352 : créer, fermer un onglet, rouvrir. Chaque note garde son texte.
#[test]
fn each_note_has_its_own_text_and_tab() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &["un", "deux", "trois"]);
    assert_eq!(bench.tabs(), ["Note 1", "Note 2", "Note 3"]);
    let place = bench.tab("Note 1");
    bench.click_at(place);
    assert_eq!(bench.text(), "un");
    // Le clavier suit la note affichée, et chaque historique reste à part.
    bench.type_text("!");
    let place = bench.tab("Note 2");
    bench.click_at(place);
    bench.press(CTRL, Key::Z);
    assert_eq!(bench.text(), "");
    bench.press(CTRL, Key::Y);

    bench.click("Fermer l'onglet : Note 2");
    bench.settle();
    assert_eq!(
        (bench.shown_name(), bench.text()),
        (Some("Note 3".to_owned()), "trois".to_owned())
    );
    assert_eq!(bench.names().len(), 3);
    assert!(file(&folder, 2).ends_with("\ndeux\n"));
    assert_eq!(bench.harness.state().loaded().count(), 2);

    // Un clic la rouvre à la fin, puis revient à son onglet sans en ajouter.
    for _ in 0..2 {
        bench.open_from_list("Note 2");
        assert_eq!(bench.tabs(), ["Note 1", "Note 3", "Note 2"]);
        assert_eq!(bench.text(), "deux");
        bench.open_from_list("Note 1");
        assert_eq!(bench.text(), "un!");
    }
}

// RG-350 : la dernière modifiée passe en haut, sauf si une autre est épinglée (RG-415).
#[test]
fn the_list_is_sorted_by_date_then_pins() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &["un", "deux", "trois"]);
    bench.settle();
    assert_eq!(bench.names(), ["Note 3", "Note 2", "Note 1"]);
    let (first, second) = (bench.note_row("Note 1"), bench.note_row("Note 2"));
    bench.choose(first, "Épingler");
    assert_eq!(bench.names(), ["Note 1", "Note 3", "Note 2"]);
    // Aussi depuis un onglet.
    let place = bench.tab("Note 3");
    bench.choose(place, "Épingler");
    assert_eq!(bench.names(), ["Note 1", "Note 3", "Note 2"]);
    let place = bench.note_row("Note 1");
    bench.choose(place, "Retirer l'épingle");
    assert_eq!(bench.names()[0], "Note 3");
    let _ = second;

    let mut bench = restart(bench, &folder);
    assert!(bench.list().is_pinned(3) && !bench.list().is_pinned(1));
    assert_eq!(bench.names()[0], "Note 3");
    bench.click("Masquer les notes");
    assert!(!bench.has("Corbeille"));
    let mut bench = restart(bench, &folder);
    bench.click("Afficher les notes");
    assert!(bench.has("Corbeille"));
}

// RG-352 : par un double-clic, dans la liste puis dans l'onglet. Le nom est dans le fichier.
#[test]
fn a_double_click_renames_a_note() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &["un", "deux"]);
    let place = bench.note_row("Note 2");
    bench.double_click(place);
    bench.write_name("Courses");
    let place = bench.tab("Note 1");
    bench.double_click(place);
    bench.write_name("Idees");
    assert_eq!(bench.tabs(), ["Idees", "Courses"]);
    // Le clavier revient à la note.
    bench.type_text("!");
    assert_eq!(bench.text(), "un!");

    // `Échap` abandonne, et un nom vide ne change rien.
    let place = bench.tab("Idees");
    bench.double_click(place);
    bench.type_text("X");
    bench.press(Modifiers::NONE, Key::Escape);
    let place = bench.tab("Idees");
    bench.double_click(place);
    bench.press(CTRL, Key::A);
    bench.press(Modifiers::NONE, Key::Backspace);
    bench.press(Modifiers::NONE, Key::Enter);
    assert_eq!(bench.tabs(), ["Idees", "Courses"]);

    // Une note sans onglet aussi.
    bench.click("Fermer l'onglet : Courses");
    bench.settle();
    let place = bench.note_row("Courses");
    bench.choose(place, "Renommer");
    bench.write_name("Achats");
    let bench = restart(bench, &folder);
    let mut names = bench.names();
    names.sort();
    assert_eq!(names, ["Achats", "Idees"]);
    assert!(file(&folder, 2).contains("name: Achats\n"));
    assert!(file(&folder, 2).ends_with("\ndeux\n"));
}

// RG-352 : la copie d'une note ouverte, puis d'une note fermée.
#[test]
fn a_note_can_be_duplicated() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &["**un** deux"]);
    let place = bench.note_row("Note 1");
    bench.choose(place, "Dupliquer");
    assert_eq!(bench.shown_name(), Some("Note 1 (copie)".to_owned()));
    assert_eq!(bench.formatted(bold()), ["un"]);
    bench.type_text("X");
    bench.click("Fermer l'onglet : Note 1");
    bench.settle();
    let place = bench.note_row("Note 1");
    bench.choose(place, "Dupliquer");
    assert_eq!(bench.text(), "un deux");
    assert_eq!(bench.close(), (None, true));
    assert!(file(&folder, 1).ends_with("\n**un** deux\n"));
    assert!(file(&folder, 3).ends_with("\n**un** deux\n"));
    assert_ne!(file(&folder, 2), file(&folder, 3));
}

// RG-351 : tirer un onglet, puis le retrouver à sa place.
#[test]
fn a_tab_can_be_dragged() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &["un", "deux", "trois"]);
    let (first, last) = (bench.tab("Note 1"), bench.rect("Note 3").right_center());
    bench.drag(first, last);
    assert_eq!(bench.tabs(), ["Note 2", "Note 3", "Note 1"]);
    let (last, second) = (bench.tab("Note 1"), bench.tab("Note 3"));
    bench.drag(last, second);
    assert_eq!(bench.tabs(), ["Note 2", "Note 1", "Note 3"]);
    let bench = restart(bench, &folder);
    assert_eq!(bench.tabs(), ["Note 2", "Note 1", "Note 3"]);
}

// RG-351 : l'onglet affiché reste visible, et la molette montre les autres.
#[test]
fn many_tabs_scroll() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &["a"; 12]);
    let window = Rect::from_min_size(Pos2::ZERO, vec2(852.0, 508.0));
    let tasks = bench.rect("0 à faire");
    bench.harness.run_steps(20);
    assert!(bench.rect("Note 12").right() < tasks.left());
    assert!(bench.rect("Nouvelle note").right() < tasks.left());
    let place = bench.rect("Note 12").center();
    bench.scroll(place, 5000.0);
    let first = bench.rect("Note 1");
    assert!(
        window.contains_rect(first) && first.left() > 160.0,
        "{first:?}"
    );
}

// RG-354, RG-355 : onglets, ordre, note affichée, position et accordéon replié.
#[test]
fn every_tab_is_there_after_reopening() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &["un", "deux"]);
    bench.paste(&"\nligne".repeat(300));
    let top = bench.note().editor.top_line();
    let place = bench.tab("Note 1");
    bench.click_at(place);
    bench.press(Modifiers::NONE, Key::Enter);
    bench.type_text(">> titre");
    bench.press(Modifiers::NONE, Key::Enter);
    bench.type_text("dedans");
    bench.click("Replier : titre");
    // Jamais modifiée : elle ne reviendra pas (RG-354).
    bench.click("Nouvelle");
    let place = bench.tab("Note 2");
    bench.click_at(place);

    let mut bench = restart(bench, &folder);
    assert_eq!(bench.names().len(), 2);
    assert_eq!(
        (bench.tabs().len(), bench.shown_name()),
        (2, Some("Note 2".to_owned()))
    );
    assert_eq!(bench.note().editor.top_line(), top);
    // L'autre n'est lue qu'une fois affichée.
    assert_eq!(bench.harness.state().loaded().count(), 1);
    let place = bench.tab("Note 1");
    bench.click_at(place);
    bench.settle();
    assert!(bench.has("Déplier : titre"));
    bench.press(Modifiers::NONE, Key::Backspace);
    assert!(bench.body().contains("deda"));
}

// RG-353, RG-420 : la plus ancienne quitte la mémoire, puis revient avec son historique.
#[test]
fn the_oldest_note_leaves_the_memory() {
    let folder = TestFolder::new();
    let mut bench = reopen(&folder);
    bench.harness.state_mut().memory = Some(25);
    for text in ["premiere", "deuxieme", "troisieme"] {
        bench.click("Nouvelle");
        bench.paste(text);
        bench.type_text("!");
    }
    bench.settle();
    let loaded = |bench: &Bench| {
        let mut ids: Vec<_> = bench.harness.state().loaded().map(|note| note.id).collect();
        ids.sort_unstable();
        ids
    };
    // 28 octets : une de trop.
    assert_eq!(loaded(&bench), [2, 3]);
    assert!(file(&folder, 1).ends_with("\npremiere!\n"));
    let place = bench.tab("Note 1");
    bench.click_at(place);
    bench.settle();
    assert_eq!(loaded(&bench), [1, 3]);
    assert_eq!(bench.text(), "premiere!");
    bench.press(CTRL, Key::Z);
    assert_eq!(bench.text(), "premiere");
    bench.press(CTRL, Key::Y);
    assert_eq!(bench.text(), "premiere!");
}

// RG-361 : « Annuler » rend la note, son onglet, et ce qui n'était pas encore enregistré.
#[test]
fn a_removed_note_can_be_brought_back() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &["un", "deux"]);
    bench.settle();
    bench.paste(" suite");
    let place = bench.note_row("Note 2");
    bench.choose(place, "Supprimer");
    assert_eq!(
        (bench.names(), bench.shown_name()),
        (vec!["Note 1".to_owned()], Some("Note 1".to_owned()))
    );
    let removed = notes(&folder).join("trash").join("2.ngbmd");
    let content = std::fs::read_to_string(&removed).expect("in the trash");
    assert!(content.ends_with("\ndeux suite\n"));
    bench.click("Annuler");
    bench.settle();
    assert_eq!(
        (bench.tabs().len(), bench.text()),
        (2, "deux suite".to_owned())
    );
    assert!(!removed.exists());
    // Son historique est resté, et la suite s'enregistre.
    bench.press(CTRL, Key::Z);
    assert_eq!(bench.text(), "deux");
    let bench = restart(bench, &folder);
    assert_eq!(bench.names().len(), 2);
    assert!(file(&folder, 2).ends_with("\ndeux\n"));

    // Le message s'efface tout seul, et la note reste dans la corbeille.
    let mut bench = bench;
    let place = bench.tab("Note 2");
    bench.choose(place, "Supprimer");
    bench.harness.run_steps(seconds(6.5));
    assert!(!bench.has("Note supprimée"));
    assert!(bench.harness.state().removing.is_empty());
    assert_eq!(bench.list().trash().len(), 1);
}

// RG-361 : une épinglée demande confirmation.
#[test]
fn removing_a_pinned_note_asks_first() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &["un"]);
    let place = bench.note_row("Note 1");
    bench.choose(place, "Épingler");
    for (answer, left) in [("Annuler", 1), ("Supprimer", 0)] {
        let place = bench.note_row("Note 1");
        bench.choose(place, "Supprimer");
        assert!(bench.has("Supprimer cette note épinglée ?"));
        bench.click(answer);
        bench.settle();
        assert_eq!(bench.names().len(), left);
    }
}

// RG-362, RG-414 : restaurer, effacer et vider, avec confirmation pour les deux derniers.
#[test]
fn the_trash_restores_and_erases() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &["un", "deux", "trois", "quatre"]);
    bench.set_day(DAY);
    bench.settle();
    for name in ["Note 1", "Note 2", "Note 3"] {
        let place = bench.note_row(name);
        bench.choose(place, "Supprimer");
    }
    bench.harness.run_steps(seconds(6.5));
    bench.click_trash();
    assert!(bench.has("Effacée dans 30 jours"));
    assert!(!bench.has("Gras"));
    bench.click("Restaurer : Note 2");
    bench.settle();
    assert_eq!(bench.names().len(), 2);
    assert_eq!(bench.tabs(), ["Note 4"]);

    let removed = |id| notes(&folder).join("trash").join(format!("{id}.ngbmd"));
    for (answer, left) in [("Annuler", 2), ("Effacer", 1)] {
        bench.click("Effacer : Note 3");
        assert!(bench.has("« Note 3 » ne pourra plus être récupérée."));
        bench.click(answer);
        bench.wait(|tool| tool.list.as_ref().is_some_and(|l| l.trash().len() == left));
        assert_eq!(removed(3).exists(), left == 2);
    }
    bench.harness.run_steps(4);
    bench.click("Tout vider");
    bench.press(Modifiers::NONE, Key::Escape);
    // `Échap` ne ferme que la question.
    assert!(removed(1).exists() && bench.has("Tout vider"));
    bench.click("Tout vider");
    let buttons = bench.harness.get_all_by_label("Tout vider");
    let place = buttons
        .map(|node| node.rect())
        .next_back()
        .expect("a button");
    bench.click_at(place.center());
    bench.wait(|tool| {
        tool.list
            .as_ref()
            .is_some_and(|list| list.trash().is_empty())
    });
    bench.harness.run_steps(4);
    assert!(!removed(1).exists());
    assert!(bench.has("La corbeille est vide."));
    bench.press(Modifiers::NONE, Key::Escape);
    bench.type_text("!");
    assert_eq!(bench.text(), "quatre!");
    bench.open_from_list("Note 2");
    assert_eq!(bench.text(), "deux");
}

// RG-363 : à l'ouverture de l'outil, et si l'appli est restée ouverte.
#[test]
fn an_old_note_leaves_the_trash() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &["un"]);
    bench.set_day(DAY);
    let place = bench.note_row("Note 1");
    bench.choose(place, "Supprimer");
    let removed = notes(&folder).join("trash").join("1.ngbmd");
    bench.set_day(DAY + Days::new(29));
    bench.click_trash();
    assert!(bench.has("Effacée dans 1 jour"));
    bench.click_trash();
    bench.settle();
    assert!(removed.exists());
    bench.set_day(DAY + Days::new(30));
    bench.click_trash();
    bench.wait(|tool| {
        tool.list
            .as_ref()
            .is_some_and(|list| list.trash().is_empty())
    });
    assert!(!removed.exists());
}

// RG-357, RG-361 : la corbeille ne peut pas être créée. Rien n'est perdu.
#[test]
fn a_failed_removal_keeps_the_note() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &["un"]);
    bench.harness.run_steps(seconds(2.5));
    bench.settle();
    let trash = notes(&folder).join("trash");
    std::fs::write(&trash, "").expect("written");
    let place = bench.note_row("Note 1");
    bench.choose(place, "Supprimer");
    assert_eq!(
        (bench.shown_name(), bench.text()),
        (Some("Note 1".to_owned()), "un".to_owned())
    );
    assert!(bench.list().trash().is_empty() && !bench.has("Note supprimée"));
    assert!(bench.harness.state().has_failed_action);
    std::fs::remove_file(&trash).expect("removed");
    let bench = restart(bench, &folder);
    assert_eq!(bench.names(), ["Note 1"]);
}

// RG-357, RG-419 : une note qui n'a pas pu être enregistrée retrouve son onglet.
#[test]
fn a_tab_never_closes_on_an_unsaved_note() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &["un"]);
    let session = folder.path().join("session");
    std::fs::write(&session, "").expect("written");
    bench.click("Fermer l'onglet : Note 1");
    bench.settle();
    assert_eq!(
        (bench.shown_name(), bench.text()),
        (Some("Note 1".to_owned()), "un".to_owned())
    );
    assert!(bench.close().0.is_some());
    std::fs::remove_file(&session).expect("removed");
    bench.click("Fermer l'onglet : Note 1");
    bench.settle();
    assert_eq!(bench.shown_name(), None);
    assert!(file(&folder, 1).ends_with("\nun\n"));
}

// RG-418 : sans dossier modifiable, tout reste en mémoire, et supprimer est définitif.
#[test]
fn a_read_only_folder_keeps_the_notes_in_memory() {
    let mut bench = Bench::with(&AppFolder::new(None), Language::French, Arc::new(|| {}));
    bench.click("Nouvelle");
    bench.type_text("un");
    bench.click("Nouvelle");
    bench.type_text("deux");
    let warning = bench.close().0.expect("a warning");
    assert!(warning.contains("2 notes ne sont pas enregistrées"));
    bench.click("Fermer l'onglet : Note 1");
    bench.open_from_list("Note 1");
    assert_eq!(bench.text(), "un");
    let place = bench.note_row("Note 1");
    bench.choose(place, "Épingler");
    assert!(!bench.list().is_pinned(1));
    bench.press(Modifiers::NONE, Key::Escape);
    let place = bench.note_row("Note 1");
    bench.choose(place, "Supprimer");
    assert!(bench.has("Supprimer cette note ?"));
    bench.click("Supprimer");
    assert_eq!(bench.names(), ["Note 2"]);
}

// RG-358, RG-417 : l'autre version arrive dans la liste. Une note illisible ne peut qu'être supprimée.
#[test]
fn other_files_are_shown_in_the_list() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &["la mienne"]);
    bench.harness.run_steps(seconds(2.5));
    bench.settle();
    let outside = file(&folder, 1).replace("la mienne", "celle d'ailleurs");
    std::fs::write(notes(&folder).join("1.ngbmd"), outside).expect("written");
    bench.type_text("!");
    // Fermer l'onglet cacherait la question.
    bench.harness.run_steps(seconds(2.5));
    bench.settle();
    bench.click("Fermer l'onglet : Note 1");
    bench.click("Conserver la version affichée");
    bench.settle();
    assert_eq!(bench.names(), ["Note 1", "Note 1"]);

    std::fs::write(notes(&folder).join("7.ngbmd"), "abîmé").expect("written");
    let mut bench = restart(bench, &folder);
    let place = bench.note_row("7.ngbmd");
    bench.double_click(place);
    bench.settle();
    assert!(bench.harness.state().panel.renaming.is_none());
    assert!(bench.harness.state().unreadable.contains_key(&7));
    let place = bench.note_row("7.ngbmd");
    bench.choose(place, "Supprimer");
    let left = std::fs::read_to_string(notes(&folder).join("trash").join("7.ngbmd"));
    assert_eq!(left.expect("in the trash"), "abîmé");
}

// RG-421 : à la taille minimale, avec le panneau, aucun bouton n'en cache un autre.
#[test]
fn the_bar_never_hides_a_button() {
    let folder = TestFolder::new();
    let bench = with_notes(&folder, &["un"]);
    let names = [
        "Aujourd'hui",
        "Un autre jour",
        "Taille : Normal",
        "Gras",
        "Code dans le texte",
        "Lien",
        "Choisir le surlignage",
        "Accordéon",
        "Puce",
        "Bloc de code",
        "Choisir le langage",
        "Rechercher dans la note",
        "Exporter",
        "Aide",
        "0 à faire",
        "Fermer l'onglet : Note 1",
        "Rechercher partout",
    ];
    let places = names.map(|name| bench.rect(name));
    for (at, place) in places.iter().enumerate() {
        assert!(place.right() <= 852.0, "{}", names[at]);
        for other in &places[at + 1..] {
            assert!(!place.shrink(1.0).intersects(*other), "{}", names[at]);
        }
    }
    assert!(places.iter().all(|place| !place.intersects(bench.editor())));
}

// RG-360 : disque très lent. Je change de note et je tape sans attendre.
#[test]
fn a_slow_disk_never_blocks_the_tabs() {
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
    is_blocked.store(true, Ordering::Relaxed);
    let place = bench.tab("Note 1");
    bench.click_at(place);
    assert!(bench.has("Ouverture…"));
    bench.click("Nouvelle");
    bench.type_text("trois");
    // Une note pas encore lue peut déjà être supprimée.
    let place = bench.note_row("Note 1");
    bench.click_with(place, PointerButton::Secondary, Modifiers::NONE);
    bench.click("Supprimer");
    bench.click("Annuler");
    assert_eq!(bench.text(), "trois");
    is_blocked.store(false, Ordering::Relaxed);
    bench.settle();
    let place = bench.tab("Note 1");
    bench.click_at(place);
    bench.settle();
    assert_eq!(bench.text(), "un");
    assert_eq!(bench.close(), (None, true));
    assert!(file(&folder, 3).ends_with("\ntrois\n"));
}

// RG-353 : avec la vraie limite. Seules les notes qui y tiennent restent en mémoire.
#[test]
fn twenty_megabytes_stay_in_memory() {
    let folder = TestFolder::new();
    let mut bench = reopen(&folder);
    let line = "0123456789".repeat(100);
    let lines: Vec<_> = (0..8000).map(|_| line.as_str()).collect();
    for _ in 0..3 {
        bench.click("Nouvelle");
        // 8 Mo par note.
        bench.paste(&lines.join("\n"));
    }
    bench.settle();
    let bytes = |bench: &Bench| -> usize {
        let notes = bench.harness.state().loaded();
        notes.map(|note| note.editing.text().bytes()).sum()
    };
    assert_eq!(bytes(&bench), 16_000_000);
    let place = bench.tab("Note 1");
    bench.click_at(place);
    bench.settle();
    assert_eq!(bench.note().editing.text().lines().len(), 8000);
    assert_eq!(bytes(&bench), 16_000_000);
}

// RG-354 : la réponse à la question des autres outils ne change rien ici.
#[test]
fn no_closing_answer_removes_a_note() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &["un", "deux"]);
    for (round, keeps) in [None, Some(true), Some(false)].into_iter().enumerate() {
        bench.type_text("!");
        let ctx = bench.harness.ctx.clone();
        let answer = keeps.map(|keeps| Answer {
            keeps,
            is_remembered: true,
        });
        assert!(bench.harness.state_mut().close(&ctx, answer));
        drop(bench);
        bench = reopen(&folder);
        assert_eq!(bench.tabs(), ["Note 1", "Note 2"]);
        assert_eq!(bench.text(), format!("deux{}", "!".repeat(round + 1)));
    }
}
