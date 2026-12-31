//! La liste des notes : ses deux groupes, leur ordre et ce qu'elle dit de chaque note (evol-0008, RG-574 à
//! RG-580, RG-590).

use super::{
    notepad_notes_test::{restart, with_notes},
    notepad_open_test::{IN_PLACE, outside},
    notepad_saving_test::{file, notes, reopen},
    *,
};
use crate::tools::notepad::domain::notes::note_list::Group;

impl Bench {
    /// Les notes d'un groupe, dans l'ordre de l'écran.
    fn names_in(&self, group: Group) -> Vec<String> {
        let ids = self.list().ids(group).into_iter();
        ids.map(|id| self.list().name(id).to_owned()).collect()
    }

    /// Tire une note jusqu'à une autre, dans le même groupe : 0 pour « Ouvertes », 1 pour « Toutes ».
    fn drag_note(&mut self, group: usize, from: &str, to: Pos2) {
        // Loin du clic précédent.
        self.harness.run_steps(20);
        let from = self.rows(from)[group].1.center();
        self.drag(from, to);
    }

    fn below(&self, group: usize, name: &str) -> Pos2 {
        self.rows(name)[group].1.center_bottom()
    }

    fn above(&self, group: usize, name: &str) -> Pos2 {
        self.rows(name)[group].1.center_top()
    }

    fn list_width(&self) -> f32 {
        self.trash_button().width()
    }

    fn resize(&mut self, width: f32) {
        self.harness.set_size(vec2(width, 508.0));
        self.harness.run_steps(4);
    }
}

// RG-578 : chaque groupe a son ordre. Celui de « Toutes » est retenu, et « Ouvertes » le reprend.
#[test]
fn a_note_is_dragged_inside_its_group() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &["un", "deux", "trois"]);
    let start = ["Note 3", "Note 2", "Note 1"];
    let end = bench.below(0, "Note 1");
    bench.drag_note(0, "Note 3", end);
    assert_eq!(bench.names_in(Group::Open), ["Note 2", "Note 1", "Note 3"]);
    assert_eq!(bench.names_in(Group::All), start);
    // Tirer n'est pas cliquer : la note affichée n'a pas changé.
    let end = bench.above(1, "Note 3");
    bench.drag_note(1, "Note 1", end);
    assert_eq!(bench.names_in(Group::All), ["Note 1", "Note 3", "Note 2"]);
    assert_eq!(bench.names_in(Group::Open), ["Note 2", "Note 1", "Note 3"]);
    assert_eq!(bench.shown_name().as_deref(), Some("Note 3"));
    // Enregistrer une note ne la déplace plus.
    bench.type_text("!");
    let bench = restart(bench, &folder);
    for group in Group::BOTH {
        assert_eq!(bench.names_in(group), ["Note 1", "Note 3", "Note 2"]);
    }
}

// RG-578 : lâchée hors de son groupe, elle s'arrête à son bout. Les épinglées restent en haut.
#[test]
fn a_dragged_note_stops_at_the_limits() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &["un", "deux", "trois"]);
    bench.settle();
    let outside = bench.below(1, "Note 1");
    bench.drag_note(0, "Note 3", outside);
    assert_eq!(bench.names_in(Group::Open), ["Note 2", "Note 1", "Note 3"]);
    assert_eq!(bench.names_in(Group::All), ["Note 3", "Note 2", "Note 1"]);

    let place = bench.note_row("Note 1");
    bench.choose(place, "Épingler");
    assert_eq!(bench.names_in(Group::Open), ["Note 1", "Note 2", "Note 3"]);
    for group in 0..2 {
        let above = bench.above(group, "Note 1");
        bench.drag_note(group, "Note 3", above);
        let below = bench.below(group, "Note 2");
        bench.drag_note(group, "Note 1", below);
    }
    for group in Group::BOTH {
        assert_eq!(bench.names_in(group), ["Note 1", "Note 3", "Note 2"]);
    }
}

// RG-578 : au bord de la liste, elle la fait défiler. Une note va donc du haut jusqu'en bas.
#[test]
fn a_dragged_note_scrolls_the_list() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &["a"; 12]);
    bench.click("Ouvertes");
    bench.harness.run_steps(20);
    let from = bench.note_row("Note 12");
    // Sans la croix d'« Ouvertes », replié : la première ligne de « Toutes » est en haut.
    let from = pos2(from.x, bench.rows("Note 12")[0].1.center().y);
    let edge = pos2(from.x, bench.trash_button().top() - 10.0);
    bench.button(from, PointerButton::Primary, true, Modifiers::NONE);
    bench.harness.hover_at(edge);
    bench.harness.run_steps(60);
    bench.button(edge, PointerButton::Primary, false, Modifiers::NONE);
    let names = bench.names_in(Group::All);
    assert_eq!(names.last().map(String::as_str), Some("Note 12"));
}

// RG-574 : l'état d'un groupe est retenu. Une recherche montre aussi un groupe replié.
#[test]
fn a_folded_group_stays_folded() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &["un", "deux"]);
    assert_eq!(bench.rows("Note 1").len(), 2);
    bench.click("Toutes");
    assert_eq!(bench.rows("Note 1").len(), 1);
    let mut bench = restart(bench, &folder);
    assert_eq!(bench.rows("Note 1").len(), 1);
    bench.click("Ouvertes");
    assert!(bench.rows("Note 1").is_empty());
    bench.click("Rechercher partout");
    bench.type_text("Note 1");
    assert_eq!(
        (bench.rows("Note 1").len(), bench.rows("Note 2").len()),
        (2, 0)
    );
    bench.press(Modifiers::NONE, Key::Escape);
    assert!(bench.rows("Note 1").is_empty());
}

// RG-575 : une note fermée ne reste que dans « Toutes ». Un clic la rouvre, en haut (RG-579).
#[test]
fn a_closed_note_stays_in_all_notes() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &["un", "deux", "trois"]);
    bench.click("Fermer : Note 1");
    bench.settle();
    assert_eq!(bench.rows("Note 1").len(), 1);
    assert!(!bench.has("Fermer : Note 1"));
    let place = bench.note_row("Note 1");
    bench.click_at(place);
    bench.settle();
    assert_eq!(bench.names_in(Group::Open), ["Note 1", "Note 3", "Note 2"]);
    assert_eq!(bench.names_in(Group::All), ["Note 3", "Note 2", "Note 1"]);
    assert_eq!(bench.text(), "un");
}

// RG-577 : la taille du fichier, pour une note ouverte, fermée, chiffrée, ou modifiée sur place.
#[test]
fn each_note_shows_its_age_and_size() {
    let (folder, elsewhere) = (TestFolder::new(), TestFolder::new());
    let mut bench = with_notes(&folder, &["un"]);
    // Pas encore de fichier.
    assert_eq!(bench.rows("Note 1")[0].0, "Note 1 : maintenant");
    bench.press(CTRL, Key::S);
    bench.settle();
    let label = |bench: &Bench, start: &str| {
        let size = std::fs::metadata(notes(&folder).join("1.ngbmd")).expect("a file");
        format!("{start}maintenant · {} octets", size.len()) == bench.rows("Note 1")[0].0
    };
    assert!(label(&bench, "Note 1 : "), "{:?}", bench.rows("Note 1"));
    bench.type_text(" de plus");
    bench.click("Fermer : Note 1");
    bench.settle();
    assert!(label(&bench, "Note 1 : "), "{:?}", bench.rows("Note 1"));

    let place = bench.note_row("Note 1");
    bench.choose(place, "Chiffrer");
    bench.click("Chiffrer le fichier");
    bench.settle();
    assert!(!file(&folder, 1).contains("de plus"));
    assert!(
        label(&bench, "Note 1 : Chiffrée, "),
        "{:?}",
        bench.rows("Note 1")
    );

    let path = outside(&elsewhere, "a.txt", "é".repeat(1024));
    bench.open_as(&path, IN_PLACE);
    let rows = bench.rows("a.txt");
    assert_eq!(rows[0].0, "a.txt : Fichier, maintenant · 2 Ko");
}

// RG-590 : la fenêtre change, pas la liste. Ma largeur est retrouvée après un redémarrage.
#[test]
fn the_width_of_the_list_does_not_follow_the_window() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &["un"]);
    let handle = pos2(bench.trash_button().right() + 5.0, 300.0);
    bench.drag(handle, handle + vec2(60.0, 0.0));
    let width = bench.list_width();
    assert!((260.0..290.0).contains(&width), "{width}");
    for size in [1600.0, 900.0, 1250.0] {
        bench.resize(size);
        assert_eq!(bench.list_width(), width);
    }
    // Trop étroite, elle réduit la liste sans oublier mon choix.
    bench.resize(600.0);
    assert!(bench.list_width() < width);
    bench.resize(900.0);
    assert_eq!(bench.list_width(), width);
    let bench = restart(bench, &folder);
    assert_eq!(bench.list_width(), width);
}

// RG-590 : la version 0.32.1 retenait une part de la fenêtre. RG-355 : ses notes ouvertes et ses épingles
// sont reprises.
#[test]
fn an_older_version_is_taken_over() {
    let folder = TestFolder::new();
    drop(restart(with_notes(&folder, &["un", "deux"]), &folder));
    let old = r#"{"shown":1,"tabs":[{"id":1},{"id":2}],"pins":[1],"panel_size":300}"#;
    std::fs::write(notes(&folder).join("index.json"), old).expect("written");
    let bench = reopen(&folder);
    let width = bench.list_width();
    // 30 % de la place, sans la séparation.
    assert!((240.0..255.0).contains(&width), "{width}");
    for group in Group::BOTH {
        assert_eq!(bench.names_in(group), ["Note 1", "Note 2"]);
    }
    assert_eq!(bench.shown_name().as_deref(), Some("Note 1"));
    let mut bench = restart(bench, &folder);
    assert_eq!(bench.list_width(), width);
    bench.resize(1600.0);
    assert_eq!(bench.list_width(), width);
    let index = std::fs::read_to_string(notes(&folder).join("index.json")).expect("an index");
    assert!(!index.contains("panel_size"), "{index}");
}

// RG-352 : « Renommer » du clic droit, à la souris. Le champ garde le clavier.
#[test]
fn the_right_click_renames_a_note() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &["un"]);
    for (group, name) in [(0, "Courses"), (1, "Idees")] {
        let old = bench.shown_name().expect("a note");
        let place = bench.rows(&old)[group].1.center();
        bench.choose(place, "Renommer");
        bench.press(CTRL, Key::A);
        bench.type_text(name);
        bench.press(Modifiers::NONE, Key::Enter);
        bench.settle();
        assert_eq!(bench.shown_name().as_deref(), Some(name));
    }
    assert_eq!(bench.text(), "un");
}

// fix-0014 : l'onglet rejoint la page par deux coins arrondis, tant que ses bords sont à l'écran.
#[test]
fn the_open_note_joins_the_page_with_round_corners() {
    let corners = |bench: &Bench| {
        let shapes = bench.harness.output().shapes.iter();
        let meshes = shapes.filter_map(|shape| match &shape.shape {
            Shape::Mesh(mesh) => Some(mesh.calc_bounds()),
            _ => None,
        });
        // La liste a aussi un dégradé, sur toute sa largeur.
        meshes.filter(|it| it.width() < 10.0).collect::<Vec<_>>()
    };
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &["un"; 12]);
    let place = bench.tab("Note 12").y;
    let [top, bottom] = corners(&bench)[..] else {
        panic!("{:?}", corners(&bench));
    };
    assert!(top.bottom() < place && place < bottom.top());
    assert_eq!(top.right(), bottom.right());
    assert!((top.height() - bottom.height()).abs() < 0.01);
    // La liste défile : la note affichée n'est plus visible.
    bench.scroll(pos2(80.0, place), -2000.0);
    assert!(corners(&bench).is_empty());
}
