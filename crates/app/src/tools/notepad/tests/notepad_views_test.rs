//! La vue des tâches (F-80) et un bloc de code agrandi (RG-345).

use eframe::egui::{CursorIcon, Shape};

use super::*;

const NOTE: &str = "\
<details><summary>Jour</summary>
- [ ] un
- [x] deux
  - [ ] trois
</details>
- [ ] quatre
fin
";

// RG-373, RG-374, RG-376
#[test]
fn the_tasks_are_listed_and_checked() {
    let mut bench = Bench::of(NOTE);
    bench.click("3 à faire");
    assert!(bench.has("Tâches de « Note 1 »"));
    for name in ["un", "trois", "quatre", "Jour", "Jour › deux"] {
        assert!(bench.has(name), "{name}");
    }
    assert!(!bench.has("deux"));
    bench.click("Toutes");
    assert!(bench.has("deux"));
    bench.click("À faire");
    assert!(!bench.has("deux"));

    // Cochée ici, elle reste visible. `Ctrl` + `Z` l'annule, et rien de plus.
    let boxes = bench.harness.get_all_by_role(Role::CheckBox);
    let place = boxes.map(|node| node.rect()).next().expect("a box");
    bench.click_at(place.center());
    assert!(bench.body().contains("- [x] un"));
    assert!(bench.has("un"));
    bench.press(CTRL, Key::Z);
    bench.press(CTRL, Key::Z);
    assert_eq!(bench.body(), NOTE);
    bench.press(CTRL, Key::Y);
    assert!(bench.body().contains("- [x] un"));
    bench.press(Modifiers::NONE, Key::Escape);
    bench.harness.get_by_label("2 à faire").click();
    bench.harness.run_steps(4);
    assert!(!bench.has("un"));
}

// RG-375 : un clic mène à la tâche, `Échap` revient à la note sans la bouger.
#[test]
fn a_click_goes_to_the_task() {
    let mut bench = Bench::of(&format!("{}{NOTE}", "ligne\n".repeat(100)));
    let place = bench.editor().center();
    bench.scroll(place, -300.0);
    let line = bench.note().editor.top_line();
    assert!(line > 0);
    bench.click("3 à faire");
    bench.press(Modifiers::NONE, Key::Escape);
    assert_eq!(bench.note().editor.top_line(), line);

    bench.click("3 à faire");
    let labels = bench.harness.get_all_by_label("trois");
    // La case porte le même nom que la tâche, et vient avant elle.
    let place = labels.map(|node| node.rect()).next_back().expect("a task");
    bench.click_at(place.center());
    assert!(bench.body().contains("<details open>"));
    assert_eq!(bench.cursor(), Place::new(103, 5));
    assert!(bench.shown().contains(&"trois".to_owned()));
    bench.type_text("X");
    assert!(bench.body().contains("- [ ] troisX"));
}

// Le texte d'une tâche commence juste après sa case.
#[test]
fn a_task_is_written_next_to_its_box() {
    let mut bench = Bench::of(NOTE);
    bench.click("3 à faire");
    let boxes = bench.harness.get_all_by_role(Role::CheckBox);
    let boxes: Vec<Rect> = boxes.map(|node| node.rect()).collect();
    let shapes = &bench.harness.output().shapes;
    for (name, place) in ["un", "trois", "quatre"].into_iter().zip(boxes) {
        let left = shapes.iter().find_map(|shape| match &shape.shape {
            Shape::Text(shape) if shape.galley.text() == name => Some(shape.pos.x),
            _ => None,
        });
        let space = left.expect("a painted task") - place.right();
        assert!((0.0..8.0).contains(&space), "{name} {space}");
    }
}

#[test]
fn a_note_without_tasks_says_so() {
    let mut bench = Bench::of("mot\n");
    bench.click("0 à faire");
    assert!(bench.has("Aucune tâche à faire dans cette note."));
    bench.click("Retour à la note (Échap)");
    bench.type_text("X");
    assert_eq!(bench.text(), "Xmot");
}

// Une très longue liste : seules les rangées visibles sont dessinées.
#[test]
fn a_long_list_of_tasks_only_draws_what_is_visible() {
    let mut bench = Bench::of(&"- [ ] tâche\n".repeat(20_000));
    bench.click("20000 à faire");
    let count = bench.harness.query_all_by_role(Role::CheckBox).count();
    assert!((5..40).contains(&count), "{count}");
}

// RG-345, RG-346 : agrandi, modifié, puis réduit au même endroit.
#[test]
fn a_block_is_changed_in_the_whole_space() {
    let code = "code\n".repeat(30);
    let body = format!("{}```java\n{code}```\nfin\n", "ligne\n".repeat(40));
    let mut bench = Bench::of(&body);
    bench.put_cursor(40, 0);
    bench.note().editor.show_cursor();
    bench.harness.run_steps(3);
    let place = bench.editor().center();
    bench.scroll(place, -150.0);
    let line = bench.note().editor.top_line();
    bench.click("Agrandir");
    assert!(
        bench.has(&format!("Java {}", icons::CARET_DOWN))
            && bench.has("30 lignes")
            // RG-573 : la barre reste, grisée.
            && bench.is_grey("Gras")
    );
    // Tout le bloc, sans la limite de 20 lignes, et rien d'autre de la note.
    bench.press(CTRL, Key::A);
    let copied = bench.copied_by(Input::Copy).expect("a text");
    assert_eq!(copied, code.trim_end());
    bench.press(CTRL, Key::Home);
    bench.type_text("**X** ");
    bench.press(Modifiers::NONE, Key::Tab);
    bench.press(CTRL, Key::End);
    bench.press(Modifiers::NONE, Key::Enter);
    bench.press(Modifiers::NONE, Key::Enter);
    bench.press(Modifiers::NONE, Key::Escape);
    let expected = body.replace("```java\ncode", "```java\n**X**   code");
    let expected = expected.replace("```\nfin", "\n\n```\nfin");
    assert_eq!(bench.body(), expected);
    assert_eq!(bench.note().editor.top_line(), line);
    // Une seule action dans la note, et le clavier lui est revenu.
    bench.press(CTRL, Key::Z);
    assert_eq!(bench.body(), body);
}

// RG-591 : l'en-tête d'un bloc agrandi a tous ses boutons.
#[test]
fn an_enlarged_block_keeps_its_buttons() {
    let mut bench = Bench::of("```json\n{\"a\":[1]}\n```\nfin\n");
    let menu = |name: &str| format!("{name} {}", icons::CARET_DOWN);
    bench.click("Agrandir");
    bench.click("Formater");
    let place = bench.rect("Copier").center();
    let copied = bench.copied_at(place).expect("a text");
    assert_eq!(copied, "{\n    \"a\": [\n        1\n    ]\n}");
    bench.click(&menu("Tab : 4"));
    bench.click("2 espaces");
    bench.click("Formater");
    bench.click(&menu("JSON"));
    bench.click("Java");
    // Le formatage n'existe que pour du JSON.
    assert!(bench.has(&menu("Java")) && !bench.has("Formater"));
    bench.click("Réduire (Échap)");
    assert!(bench.has("Agrandir") && bench.body().contains("\n  \"a\": ["));
    assert!(bench.body().starts_with("```java"));
}

// fix-0018, RG-392 : ses boutons réagissent à la souris comme ceux du bloc dans la note.
#[test]
fn the_buttons_of_an_enlarged_block_react_to_the_mouse() {
    let mut bench = Bench::of("```json\n{\"a\":[1]}\n```\nfin\n");
    bench.click("Agrandir");
    let menu = |name: &str| format!("{name} {}", icons::CARET_DOWN);
    let color_of = |bench: &Bench, name: &str| {
        let shapes = &bench.harness.output().shapes;
        let found = shapes.iter().find_map(|shape| match &shape.shape {
            Shape::Text(shape) if shape.galley.text() == name => Some(shape.fallback_color),
            _ => None,
        });
        found.expect("a painted button")
    };
    let names = [
        menu("JSON"),
        menu("Tab : 4"),
        "Formater".to_owned(),
        "Copier".to_owned(),
        "Réduire (Échap)".to_owned(),
    ];
    for name in &names {
        let place = bench.rect(name).center();
        bench.harness.hover_at(place + vec2(0.0, 200.0));
        bench.harness.run_steps(3);
        let at_rest = color_of(&bench, name);
        bench.harness.hover_at(place);
        bench.harness.run_steps(3);
        let cursor = bench.harness.output().platform_output.cursor_icon;
        assert_eq!(cursor, CursorIcon::PointingHand, "{name}");
        assert_ne!(color_of(&bench, name), at_rest, "{name}");
    }
}
