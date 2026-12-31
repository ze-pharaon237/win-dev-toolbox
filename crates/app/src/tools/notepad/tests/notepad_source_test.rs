//! Voir et modifier le code source d'une note (ADR 0048).

use std::fs;

use eframe::egui::{Color32, Shape};

use super::{
    notepad_notes_test::{restart, with_notes},
    notepad_open_test::{IN_PLACE, outside},
    notepad_saving_test::{file, reopen, seconds},
    ui::files::export_dialog::NewFile,
    *,
};

const SHOW: &str = "Afficher le code source";
const LEAVE: &str = "Revenir à la mise en forme";
const ALT: Modifiers = Modifiers::ALT;

impl Bench {
    fn source_view(&mut self) -> &mut ui::views::source_view::SourceView {
        match &mut self.note().view {
            View::Source(view) => view,
            _ => panic!("no source"),
        }
    }

    fn source(&mut self) -> String {
        self.source_view().source().text()
    }

    /// Remplace tout le source, comme au clavier.
    fn rewrite(&mut self, text: &str) {
        self.press(CTRL, Key::A);
        self.paste(text);
    }

    fn is_in_source(&mut self) -> bool {
        matches!(self.note().view, View::Source(_))
    }

    /// Le message de l'erreur, s'il y en a un.
    fn problem(&self) -> Option<String> {
        let mut links = self.harness.query_all_by_role(Role::Link);
        links.next().and_then(|link| link.accesskit_node().label())
    }

    /// Les numéros dont la couleur n'est pas celle des autres.
    fn marked_numbers(&self) -> Vec<String> {
        let visuals = self.harness.ctx.global_style().visuals.clone();
        let numbers = self.numbers().into_iter();
        let marked = numbers.filter(|(_, _, color)| *color == visuals.panel_fill);
        marked.map(|(text, ..)| text).collect()
    }

    /// Ce qui est dessiné à gauche du texte, de haut en bas : le numéro, sa hauteur et sa couleur.
    fn numbers(&self) -> Vec<(String, f32, Color32)> {
        let editor = self.editor();
        let shapes = self.harness.output().shapes.iter();
        let texts = shapes.filter_map(|shape| match &shape.shape {
            Shape::Text(text) => Some((&text.galley, text.visual_bounding_rect())),
            _ => None,
        });
        let numbers = texts.filter(|(galley, place)| {
            galley.text().parse::<usize>().is_ok()
                && editor.contains(place.center())
                && place.right() < editor.left() + 40.0
        });
        numbers
            .map(|(galley, place)| {
                let color = galley.job.sections[0].format.color;
                (galley.text().to_owned(), place.center().y, color)
            })
            .collect()
    }

    fn is_grey(&self, name: &str) -> bool {
        let button = self.harness.get_by_label(name);
        button.accesskit_node().is_disabled()
    }
}

// RG-462, RG-463 : le bouton dit où il mène, à gauche de la loupe. La barre est grisée dans le source.
#[test]
fn the_button_shows_the_source_and_back() {
    let mut bench = Bench::of("un **mot**\n- [ ] <c:red>a</c>\n");
    let (button, search) = (bench.rect(SHOW), bench.rect("Rechercher dans la note"));
    assert!(button.right() <= search.left() && button.center().y == search.center().y);
    let grey = ["Gras", "Tâche", "Lien", "Aujourd'hui", "Taille : Normal"];
    assert!(!grey.iter().any(|name| bench.is_grey(name)));
    bench.click(SHOW);
    assert_eq!(bench.source(), "un **mot**\n- [ ] <c:red>a</c>");
    assert_eq!(bench.shown(), ["un **mot**", "- [ ] <c:red>a</c>"]);
    assert!(!bench.has(SHOW));
    for name in grey {
        assert!(bench.is_grey(name), "{name}");
    }
    assert!(!bench.is_grey("Rechercher dans la note") && !bench.is_grey("Exporter"));
    // Un bouton grisé n'a pas de raccourci, et taper du Markdown ne met rien en forme.
    bench.shortcut(ALT, 'T');
    bench.type_text("*a* ");
    assert_eq!(bench.source(), "*a* un **mot**\n- [ ] <c:red>a</c>");
    bench.click(LEAVE);
    assert_eq!(bench.body(), "*a* un **mot**\n- [ ] <c:red>a</c>\n");
}

// RG-463 : un numéro par ligne, même coupée à l'écran.
#[test]
fn source_lines_are_numbered() {
    let mut bench = Bench::of(&format!("un\n{}\ntrois\n", "mot ".repeat(100)));
    assert!(bench.numbers().is_empty());
    bench.click(SHOW);
    let numbers = bench.numbers();
    let texts: Vec<_> = numbers.iter().map(|(text, ..)| &**text).collect();
    assert_eq!(texts, ["1", "2", "3"]);
    let gaps: Vec<_> = numbers
        .windows(2)
        .map(|pair| pair[1].1 - pair[0].1)
        .collect();
    assert!(gaps[1] > 1.5 * gaps[0], "{gaps:?}");
}

// RG-465 : le retour est refusé, le message mène à la ligne, et rien de tapé ne change.
#[test]
fn a_problem_keeps_me_in_the_source() {
    let mut bench = Bench::of("un\n");
    bench.click(SHOW);
    let broken = "un\n<c:bleu>deux</c>\ntrois";
    bench.rewrite(broken);
    assert_eq!(bench.problem(), None);
    bench.click(LEAVE);
    assert!(bench.is_in_source());
    assert_eq!(bench.source(), broken);
    let message = bench.problem().expect("a message");
    assert!(message.starts_with("Ligne 2 : "), "{message}");
    assert_eq!(bench.marked_numbers(), ["2"]);
    // RG-15 : ce que j'ai tapé n'est pas cité.
    assert!(!message.contains("bleu") && !message.contains("deux"));
    bench.click(&message);
    let cursor = bench.source_view().source_cursor();
    assert_eq!(cursor, Place::new(1, 0));

    // Il suit ce que je corrige.
    bench.press(CTRL, Key::Home);
    bench.press(Modifiers::NONE, Key::Enter);
    bench.harness.run_steps(seconds(0.5));
    assert!(
        bench
            .problem()
            .expect("a message")
            .starts_with("Ligne 3 : ")
    );
    bench.rewrite("un\n<c:blue>deux</c>\ntrois");
    bench.harness.run_steps(seconds(0.5));
    assert_eq!(bench.problem(), None);
    assert!(bench.marked_numbers().is_empty());
    bench.click(LEAVE);
    assert_eq!(bench.body(), "un\n<c:blue>deux</c>\ntrois\n");
}

// RG-466 : l'historique du source, celui de la note, et le premier retrouvé si rien n'a changé.
#[test]
fn each_view_has_its_history() {
    let mut bench = Bench::of("un\n");
    bench.click(SHOW);
    bench.press(CTRL, Key::End);
    bench.type_text(" deux");
    bench.press(Modifiers::NONE, Key::Enter);
    bench.type_text("trois");
    bench.press(CTRL, Key::Z);
    assert_eq!(bench.source(), "un deux\n");
    bench.press(CTRL, Key::Y);
    bench.click(LEAVE);
    assert_eq!(bench.body(), "un deux\ntrois\n");
    bench.click(SHOW);
    bench.press(CTRL, Key::Z);
    assert_eq!(bench.source(), "un deux\n");
    bench.press(CTRL, Key::Y);
    bench.click(LEAVE);
    bench.press(CTRL, Key::Z);
    assert_eq!(bench.body(), "un\n");
    // La note a changé : le source repart d'elle.
    bench.click(SHOW);
    assert_eq!(bench.source(), "un");
    bench.press(CTRL, Key::Z);
    assert_eq!(bench.source(), "un");
}

// RG-467 : regarder n'enregistre rien, et la note s'ouvre toujours mise en forme.
#[test]
fn looking_changes_nothing() {
    let (folder, elsewhere) = (TestFolder::new(), TestFolder::new());
    let bench = with_notes(&folder, &["un"]);
    let mut bench = restart(bench, &folder);
    let path = outside(&elsewhere, "a.md", "* __un__\r\n");
    for is_file in [false, true] {
        if is_file {
            bench.open_as(&path, IN_PLACE);
        }
        let revision = bench.note().editing.revision();
        for button in [SHOW, LEAVE, SHOW] {
            bench.click(button);
            assert!(!bench.note().keeping.is_unsaved(), "{button}");
        }
        bench.click(LEAVE);
        assert_eq!(bench.note().editing.revision(), revision);
        bench.click(SHOW);
    }
    let mut bench = restart(bench, &folder);
    assert!(!bench.is_in_source());
    assert_eq!(fs::read_to_string(&path).expect("a file"), "* __un__\r\n");
}

// RG-468 : enregistré tout seul, comme la note, et sans une deuxième fois au retour.
#[test]
fn the_source_is_saved_while_i_type() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &["un"]);
    bench.harness.run_steps(seconds(2.5));
    bench.wait_for_disk();
    bench.click(SHOW);
    bench.rewrite("**deux**");
    bench.harness.run_steps(seconds(2.5));
    bench.wait_for_disk();
    assert!(file(&folder, 1).ends_with("\nname: Note 1\n---\n**deux**\n"));
    bench.click(LEAVE);
    assert!(!bench.note().keeping.is_unsaved());
    assert_eq!(bench.body(), "**deux**\n");
}

// RG-458, RG-468 : sans enregistrement automatique, la copie de secours garde le source.
#[test]
fn an_unsaved_source_has_a_backup() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &["un"]);
    bench.harness.run_steps(seconds(2.5));
    bench.wait_for_disk();
    bench.harness.state_mut().settings.saves_notes = false;
    bench.click(SHOW);
    bench.rewrite("<u>deux");
    bench.harness.run_steps(seconds(2.5));
    bench.wait(|tool| tool.loaded().all(|note| note.keeping.is_backed_up()));
    assert!(file(&folder, 1).ends_with("\n---\nun\n"));
    // Une coupure.
    drop(bench);
    let mut bench = reopen(&folder);
    assert_eq!(bench.source(), "<u>deux");
    assert!(bench.problem().is_some());
}

// RG-468 : la recherche et l'export portent sur ce que je vois.
#[test]
fn the_source_is_searched_and_exported() {
    let folder = TestFolder::new();
    let mut bench = Bench::of("un **deux**\ntrois\n");
    bench.shortcut(ALT, 'F');
    bench.type_text("**");
    bench.wait(|tool| tool.searches.in_note.waiting_for().is_none());
    bench.harness.run_steps(3);
    assert!(bench.has("0 résultats") || bench.has("0 résultat"));
    bench.click(SHOW);
    bench.wait(|tool| tool.searches.in_note.waiting_for().is_none());
    bench.harness.run_steps(3);
    assert!(bench.has("2 résultats"));

    let path = folder.path().join("a.txt");
    let answer = path.clone();
    bench.harness.state_mut().exports.pick = Arc::new(move |_: &NewFile| Some(answer.clone()));
    bench.rewrite("- **quatre**\ncinq");
    for (is_selection, expected) in [(false, "- quatre\ncinq\n"), (true, "- quatre\n")] {
        if is_selection {
            bench.press(CTRL, Key::Home);
            bench.press(Modifiers::SHIFT, Key::End);
        }
        bench.shortcut(ALT, 'S');
        if is_selection {
            bench.click("La sélection");
        }
        bench.click("Texte (.txt)");
        bench.click("Choisir l'emplacement…");
        bench.wait(|tool| tool.exports.writing.is_none());
        assert_eq!(fs::read_to_string(&path).expect("a file"), expected);
    }
}

// RG-469 : fermé avec une erreur, le source revient tel quel, puis s'ouvre mis en forme une fois corrigé.
#[test]
fn a_problem_survives_closing() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &["un"]);
    bench.click(SHOW);
    let broken = "<details><summary>**a**</summary>\n__b";
    bench.rewrite(broken);
    let mut bench = restart(bench, &folder);
    assert_eq!(bench.source(), broken);
    let message = bench.problem().expect("a message");
    assert!(message.starts_with("Ligne 1 : "), "{message}");
    // Ni le nom, ni la copie ne perdent l'erreur.
    bench.click("Fermer l'onglet : Note 1");
    bench.wait_for_disk();
    let mut bench = restart(bench, &folder);
    let row = bench.note_row("Note 1");
    bench.click_with(row, PointerButton::Secondary, Modifiers::NONE);
    bench.click("Dupliquer");
    bench.wait(|tool| tool.reading.is_empty());
    bench.harness.run_steps(4);
    assert_eq!(bench.source(), broken);
    bench.press(CTRL, Key::End);
    bench.press(Modifiers::NONE, Key::Enter);
    bench.type_text("</details>");
    bench.click(LEAVE);
    assert!(!bench.is_in_source());
    let mut bench = restart(bench, &folder);
    assert!(!bench.is_in_source());
    assert_eq!(
        bench.body(),
        "<details><summary>**a**</summary>\n\\_\\_b\n</details>\n"
    );
}

// RG-353, RG-466 : une note libérée en plein source garde ce qui a changé, et de quoi l'annuler.
#[test]
fn a_freed_source_can_still_be_undone() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &["premiere", "deuxieme"]);
    bench.click(SHOW);
    bench.rewrite("**troisieme**");
    let place = bench.rect("Note 1").left_center() + vec2(12.0, 0.0);
    bench.click_at(place);
    bench.wait_for_disk();
    // Dans l'autre onglet, le source attend.
    assert!(matches!(
        bench.harness.state().others[&2].view,
        View::Source(_)
    ));
    bench.harness.state_mut().memory = Some(10);
    bench.wait(|tool| !tool.others.contains_key(&2));
    let place = bench.rect("Note 2").left_center() + vec2(12.0, 0.0);
    bench.click_at(place);
    bench.wait(|tool| tool.reading.is_empty());
    bench.harness.run_steps(4);
    assert_eq!(bench.body(), "**troisieme**\n");
    bench.press(CTRL, Key::Z);
    assert_eq!(bench.body(), "deuxieme\n");
}

// RG-462, RG-464 : le texte exact d'un `.md`, jamais refusé. Un `.txt` n'a pas de source.
#[test]
fn a_file_shows_its_exact_text() {
    let (folder, elsewhere) = (TestFolder::new(), TestFolder::new());
    let text = "Titre\r\n=====\r\n\r\n* __un__\r\n+ deux\r\n";
    let path = outside(&elsewhere, "a.md", text);
    let mut bench = reopen(&folder);
    bench.harness.state_mut().settings.saves_files = false;
    bench.open_as(&path, IN_PLACE);
    bench.click(SHOW);
    let shown = text.replace("\r\n", "\n");
    assert_eq!(bench.source(), shown);
    bench.rewrite(&shown.replace("* __un__", "- __un__\n</details>"));
    bench.click(LEAVE);
    assert_eq!(bench.problem(), None);
    // Enregistré depuis la mise en forme : ce que j'ai écrit dans le source, et ses fins de ligne.
    bench.press(CTRL, Key::S);
    bench.wait_for_disk();
    let expected = text.replace("* __un__", "- __un__\r\n</details>");
    assert_eq!(fs::read_to_string(&path).expect("a file"), expected);
    bench.press(CTRL, Key::Z);
    bench.press(CTRL, Key::S);
    bench.wait_for_disk();
    assert_eq!(fs::read_to_string(&path).expect("a file"), text);

    let path = outside(&elsewhere, "a.txt", "un");
    bench.open_as(&path, IN_PLACE);
    assert!(!bench.has(SHOW) && !bench.has(LEAVE));
}
