//! Un long bloc de code qui défile dans la note (F-91, RG-669 à RG-676).

use std::{fmt::Write as _, time::Instant};

use super::{domain::text::block_height::BlockHeight, *};

const REDUCE: &str = "Réduire en écrivant ailleurs";

fn code(count: usize) -> String {
    let mut code = String::new();
    for line in 1..=count {
        writeln!(code, "code {line}").expect("a text");
    }
    code
}

/// Un long bloc entre deux lignes, puis de quoi faire défiler la note.
fn note(info: &str, count: usize) -> String {
    let after = "suite\n".repeat(80);
    format!("avant\n```{info}\n{}```\napres\n{after}", code(count))
}

impl Bench {
    fn shows(&self, line: &str) -> bool {
        self.shown().iter().any(|shown| shown == line)
    }

    /// Du haut de l'en-tête au haut de la dernière rangée.
    fn block_height(&self, footer: &str) -> f32 {
        self.rect(footer).top() - self.rect("Agrandir").top()
    }

    fn click_nth(&mut self, name: &str, nth: usize) {
        let mut found = self.harness.query_all_by_label(name);
        found.nth(nth).expect("a button").click();
        drop(found);
        self.harness.run_steps(3);
    }

    fn show_all(count: usize) -> String {
        format!("Tout afficher ({count} lignes)")
    }

    /// Le milieu du code affiché.
    fn in_block(&self, footer: &str) -> Pos2 {
        let (top, bottom) = (self.rect("Agrandir").bottom(), self.rect(footer).top());
        pos2(self.editor().center().x, (top + bottom) / 2.0)
    }
}

// RG-669, RG-670 : le bloc défile, puis la note une fois au bout.
#[test]
fn the_wheel_scrolls_the_block_then_the_note() {
    let mut bench = Bench::of(&note("lines=10", 60));
    let footer = Bench::show_all(60);
    assert!(bench.shows("code 10") && !bench.shows("code 12"));
    let (header, height) = (bench.rect("Agrandir"), bench.block_height(&footer));
    let place = bench.in_block(&footer);
    bench.scroll(place, -240.0);
    assert!(!bench.shows("code 9") && bench.shows("code 20") && bench.shows("avant"));
    assert_eq!(bench.rect("Agrandir"), header);
    assert_eq!(bench.block_height(&footer), height);
    bench.scroll(place, -9000.0);
    // Le même geste continue dans la note : le bout du bloc est passé.
    assert!(!bench.shows("avant"));
    bench.harness.run_steps(20);
    let place = bench.editor().center();
    bench.scroll(place, 90_000.0);
    bench.harness.run_steps(20);
    assert!(bench.shows("avant") && bench.shows("code 60"));
    let place = bench.in_block(&footer);
    bench.scroll(place, 9000.0);
    assert!(bench.shows("code 1") && bench.shows("avant"));
}

// RG-670 : un défilement commencé dans la note ne s'arrête pas sur un bloc.
#[test]
fn one_gesture_crosses_a_block() {
    let text = format!("{}{}", "avant\n".repeat(12), note("lines=10", 60));
    let mut bench = Bench::of(&text);
    let top = bench.editor().center_top() + vec2(0.0, 60.0);
    for _ in 0..30 {
        bench.turn(top, -60.0);
        bench.harness.run_steps(1);
    }
    bench.harness.run_steps(10);
    assert!(!bench.shows("avant") && !bench.shows("code 30"));
}

// RG-672 : tirer la barre ne change jamais le cadre du bloc, à aucune image.
#[test]
fn dragging_the_bar_keeps_the_block_in_place() {
    let mut bench = Bench::of(&note("lines=10", 400));
    let footer = Bench::show_all(400);
    let (header, last) = (bench.rect("Agrandir"), bench.rect(&footer));
    let frame = |bench: &Bench| {
        let shapes = bench.harness.output().shapes.iter();
        let frames = shapes.filter_map(|shape| match &shape.shape {
            Shape::Rect(shape) => Some(shape.rect),
            _ => None,
        });
        let header = header.center();
        let around = frames.filter(|rect| rect.contains(header) && rect.contains(last.center()));
        // Le plus petit : la page contient aussi le bloc.
        around.min_by(|one, other| one.height().total_cmp(&other.height()))
    };
    let before = frame(&bench).expect("a frame");
    assert!(before.height() < bench.editor().height());
    // Au bord droit du code.
    let bar = pos2(before.right() - 6.0, header.bottom() + 24.0);
    bench.button(bar, PointerButton::Primary, true, Modifiers::NONE);
    for step in 1..40 {
        bench.harness.hover_at(bar + vec2(0.0, step as f32 * 4.0));
        bench.harness.run_steps(1);
        assert_eq!(bench.rect("Agrandir"), header, "{step}");
        assert_eq!(bench.rect(&footer), last, "{step}");
        assert_eq!(frame(&bench), Some(before), "{step}");
    }
    let end = bar + vec2(0.0, 160.0);
    bench.button(end, PointerButton::Primary, false, Modifiers::NONE);
    assert!(bench.shows("avant") && !bench.shows("code 1"));
    // La note n'a pas reçu ces clics.
    assert!(bench.selected().is_empty() && bench.cursor() == Place::default());
}

// RG-671, RG-673 : pour ce bloc seulement, et gardé avec la note.
#[test]
fn the_height_of_one_block_is_chosen() {
    let text = format!("```\n{0}```\na\n```\n{0}```\n", code(30));
    let mut bench = Bench::of(&text);
    bench.harness.state_mut().settings.short_block = BlockHeight::new(5);
    bench.harness.run_steps(3);
    let button = |count: usize| format!("Lignes visibles : {count} {}", icons::CARET_DOWN);
    bench.click_nth(&button(5), 0);
    for height in ["3", "5", "10", "20", "30", "50", "100"] {
        assert!(bench.has(height), "{height}");
    }
    bench.click("3");
    assert!(bench.has(&button(3)) && bench.has(&button(5)));
    assert_eq!(bench.body(), text.replacen("```", "```lines=3", 1));
}

// RG-671 : tout le bloc, puis sa hauteur.
#[test]
fn the_whole_block_is_shown() {
    let mut bench = Bench::of(&note("lines=3", 15));
    bench.click(&Bench::show_all(15));
    assert!(bench.shows("code 1") && bench.shows("code 15"));
    bench.click("Réduire");
    assert!(bench.shows("code 3") && !bench.shows("code 5"));
    // Un bloc assez court n'a pas de dernière rangée.
    let bench = Bench::of(&note("lines=10", 10));
    assert!(bench.shows("code 10") && !bench.has(REDUCE));
}

// RG-676 : seul le bloc coché se réduit, quand j'écris ailleurs. Écrire dedans ne le réduit pas.
#[test]
fn a_checked_block_is_reduced_when_writing_elsewhere() {
    let block = format!("```lines=3\n{}```\n", code(6));
    let mut bench = Bench::of(&format!("{block}milieu\n{block}fin\n"));
    for _ in 0..2 {
        bench.click_nth(&Bench::show_all(6), 0);
    }
    bench.click_nth(REDUCE, 1);
    assert_eq!(bench.body().matches("reduce=yes").count(), 1);
    bench.put_cursor(8, 0);
    bench.type_text("X");
    assert!(!bench.has(&Bench::show_all(6)));
    // Un clic ailleurs ne suffit pas.
    bench.put_cursor(13, 0);
    assert!(!bench.has(&Bench::show_all(6)));
    let before = bench.note().editing.text().lines().len();
    bench.type_text("Y");
    assert_eq!(bench.note().editing.text().lines().len(), before);
    assert_eq!(bench.harness.get_all_by_label("Réduire").count(), 1);
    assert_eq!(
        bench.harness.get_all_by_label(&Bench::show_all(6)).count(),
        1
    );
}

// RG-674 : le curseur, au clavier, et une ligne lointaine. Le bloc ne s'ouvre pas.
#[test]
fn the_block_follows_the_cursor() {
    let mut bench = Bench::of(&note("lines=5", 40));
    let footer = Bench::show_all(40);
    bench.put_cursor(0, 0);
    bench.press(Modifiers::NONE, Key::ArrowDown);
    for line in 1..=40 {
        assert_eq!(bench.cursor().line, line);
        let code = format!("code {line}");
        assert!(bench.shows(&code) && bench.has(&footer), "{line}");
        bench.press(Modifiers::NONE, Key::ArrowDown);
    }
    assert_eq!(bench.cursor().line, 41);
    for line in (1..=40).rev() {
        bench.press(Modifiers::NONE, Key::ArrowUp);
        assert_eq!(bench.cursor().line, line);
        assert!(bench.shows(&format!("code {line}")), "{line}");
    }
    bench.note().editing.go_to(25);
    bench.note().editor.show_cursor();
    bench.harness.run_steps(3);
    assert!(bench.shows("code 25") && !bench.shows("code 1") && bench.has(&footer));
}

// RG-674 : la souris sort du bloc en sélectionnant. Le code défile, puis la note est sélectionnée.
#[test]
fn a_selection_scrolls_the_block() {
    let mut bench = Bench::of(&note("lines=5", 30));
    let footer = Bench::show_all(30);
    let start = bench.in_block(&footer);
    bench.button(start, PointerButton::Primary, true, Modifiers::NONE);
    let below = pos2(start.x, bench.rect(&footer).bottom() + 20.0);
    bench.harness.hover_at(below);
    bench.harness.run_steps(3);
    let line = bench.cursor().line;
    assert!((4..30).contains(&line), "{line}");
    assert!(bench.has(&footer));
    bench.harness.run_steps(200);
    assert!(bench.cursor().line > 30);
    bench.button(below, PointerButton::Primary, false, Modifiers::NONE);
    assert!(bench.selected().contains("code 30"));
}

// RG-672 : une ligne coupée à l'écran en prend plusieurs. Le bloc garde sa hauteur.
#[test]
fn wrapped_lines_do_not_change_the_height() {
    let long = "mot ".repeat(200);
    let lines: String = (0..20).map(|at| format!("{at}\n{long}\n")).collect();
    let mut bench = Bench::of(&format!("```lines=10\n{lines}```\nfin\n"));
    let footer = Bench::show_all(40);
    let height = bench.block_height(&footer);
    let place = bench.in_block(&footer);
    for _ in 0..30 {
        bench.scroll(place, -37.0);
        assert_eq!(bench.block_height(&footer), height);
    }
    assert!(!bench.shows("0"));
}

// RG-675 : tout le bloc, lignes cachées comprises.
#[test]
fn the_whole_code_is_copied() {
    let mut bench = Bench::of(&note("lines=3", 30));
    let place = bench.rect("Copier").center();
    let copied = bench.copied_at(place).expect("a text");
    assert_eq!(copied, code(30).trim_end());
}

// RG-669 : n'importe quelle suite d'actions, avec plusieurs blocs, dont un dans un accordéon.
#[test]
fn any_sequence_of_actions_is_safe_around_blocks() {
    let mut random = Random::new();
    let long = "mot ".repeat(4000);
    let text = format!(
        "a\n```lines=3\n{0}```\n```lines=5 reduce=yes\n{0}{long}\n{0}```\n<details open><summary>t</summary>\n```\n{0}```\n</details>\nb\n",
        code(30)
    );
    // La note commence aussi par un bloc : défilé, il l'a déjà figée.
    let short = format!("```lines=3\n{}```\n", code(8));
    let mut bench = Bench::of(&text);
    let keys = [
        Key::ArrowUp,
        Key::ArrowDown,
        Key::PageUp,
        Key::PageDown,
        Key::Backspace,
        Key::Delete,
        Key::Enter,
        Key::End,
    ];
    for round in 0..300 {
        if round == 150 {
            bench.write_again(&short);
        }
        let area = bench.editor();
        let (x, y) = (random.below(100) as f32, random.below(100) as f32);
        let place = area.min + (area.size() + vec2(10.0, 0.0)) * vec2(x, y) / 100.0;
        let other = area.min + area.size() * vec2(y, x) / 100.0;
        let modifiers = random.pick(&[Modifiers::NONE, Modifiers::SHIFT, CTRL]);
        match random.below(10) {
            0 => bench.press(CTRL, random.pick(&[Key::Z, Key::Y])),
            1 => bench.type_text(&random.text()),
            2 | 3 => bench.click_with(place, PointerButton::Primary, modifiers),
            4 => bench.drag(place, other),
            5..=7 => bench.scroll(place, 900.0 - 20.0 * y),
            _ => bench.press(modifiers, random.pick(&keys)),
        }
        bench.press(Modifiers::NONE, Key::Escape);
        let note = bench.note();
        assert!(note.editor.top_line() < note.editing.text().lines().len());
        assert_levels(note.editing.text().lines());
    }
}

// Défiler dans un très long bloc ne relit pas tout le bloc à chaque image.
#[test]
fn a_huge_block_scrolls_quickly() {
    let mut bench = Bench::of(&note("lines=10", 150_000));
    let place = bench.in_block(&Bench::show_all(150_000));
    let started = Instant::now();
    for _ in 0..20 {
        bench.scroll(place, -400.0);
    }
    let per_frame = started.elapsed() / 200;
    println!("{per_frame:?} par image");
    assert!(!bench.shows("code 1") && bench.shows("avant"));
    // Sans optimisation, et avec d'autres tests en même temps.
    assert!(per_frame < Duration::from_millis(60), "{per_frame:?}");
}
