//! Le zoom de la note (F-93).

use super::*;

/// Un peu de tout : chaque texte n'y est qu'une fois.
const NOTE: &str = "\
<s:h1>grand titre</s>
<details open><summary>accordéon</summary>
- [ ] tâche à faire
  - puce dessous
> citation dedans
```
let code = 1;
```
</details>
dernière ligne
";

impl Bench {
    fn zoom(&self) -> u16 {
        self.harness.state().settings.zoom
    }

    fn set_zoom(&mut self, zoom: u16) {
        self.harness.state_mut().settings.zoom = zoom;
        self.harness.run_steps(4);
    }

    /// `Ctrl` + molette. Vers l'avant si c'est positif.
    fn turn_with_ctrl(&mut self, at: Pos2, unit: MouseWheelUnit, delta: f32) {
        self.harness.hover_at(at);
        self.event(Input::MouseWheel {
            unit,
            delta: vec2(0.0, delta),
            phase: TouchPhase::Move,
            source: MouseWheelSource::Wheel,
            modifiers: CTRL,
        });
    }

    /// Où ce texte est peint.
    fn painted_at(&self, text: &str) -> Option<Rect> {
        let mut found = None;
        self.harness.each_shape(|shape| {
            if let Shape::Text(shape) = shape
                && shape.galley.text() == text
            {
                found = Some(shape.galley.rect.translate(shape.pos.to_vec2()));
            }
        });
        found
    }

    /// La ligne de la note peinte à cette hauteur.
    fn line_at(&self, y: f32) -> Option<String> {
        let mut found = None;
        self.harness.each_shape(|shape| {
            if let Shape::Text(shape) = shape
                && shape.galley.text().starts_with("ligne ")
                && shape
                    .galley
                    .rect
                    .translate(shape.pos.to_vec2())
                    .y_range()
                    .contains(y)
            {
                found = Some(shape.galley.text().to_owned());
            }
        });
        found
    }
}

fn long_note() -> String {
    (0..300).map(|line| format!("ligne {line}\n")).collect()
}

// RG-685, RG-689 : un cran change de 10 %, et la note ne change pas.
#[test]
fn the_wheel_with_ctrl_zooms_the_note() {
    let mut bench = Bench::of(&long_note());
    let (revision, at) = (bench.note().editing.revision(), bench.editor().center());
    let before = bench.shown();
    bench.turn_with_ctrl(at, MouseWheelUnit::Line, 1.0);
    assert_eq!(bench.zoom(), 110);
    bench.turn_with_ctrl(at, MouseWheelUnit::Line, -1.0);
    bench.turn_with_ctrl(at, MouseWheelUnit::Line, -1.0);
    assert_eq!(bench.zoom(), 90);
    // Un pavé tactile envoie beaucoup de petits mouvements : il en faut plusieurs pour un cran.
    bench.turn_with_ctrl(at, MouseWheelUnit::Point, 25.0);
    assert_eq!(bench.zoom(), 90);
    bench.turn_with_ctrl(at, MouseWheelUnit::Point, 25.0);
    assert_eq!(bench.zoom(), 100);
    assert_eq!(bench.shown(), before);
    // Sans `Ctrl`, la note défile, au même zoom.
    bench.scroll(at, -300.0);
    assert_eq!(bench.zoom(), 100);
    assert!(bench.shown() != before);
    assert_eq!(bench.note().editing.revision(), revision);
    // Hors de la note, rien.
    let above = pos2(at.x, bench.editor().top() - 20.0);
    bench.turn_with_ctrl(above, MouseWheelUnit::Line, 1.0);
    assert_eq!(bench.zoom(), 100);
}

// RG-685 : les limites, et les touches, qui ne zooment pas toute l'appli.
#[test]
fn the_keys_zoom_only_the_note() {
    let mut bench = Bench::of(NOTE);
    for _ in 0..20 {
        bench.press(CTRL, Key::Plus);
    }
    assert_eq!(bench.zoom(), 250);
    bench.press(CTRL, Key::Num0);
    assert_eq!(bench.zoom(), 100);
    bench.press(CTRL, Key::Equals);
    assert_eq!(bench.zoom(), 110);
    for _ in 0..20 {
        bench.press(CTRL, Key::Minus);
    }
    assert_eq!(bench.zoom(), 50);
    assert_eq!(bench.harness.ctx.zoom_factor(), 1.0);
    assert_eq!(bench.body(), NOTE);
}

// RG-688
#[test]
fn the_bottom_bar_goes_back_to_the_plain_zoom() {
    let mut bench = Bench::of(NOTE);
    assert!(!bench.has("100 %"));
    bench.set_zoom(130);
    bench.click("130 %");
    assert_eq!(bench.zoom(), 100);
    assert!(!bench.has("130 %") && !bench.has("100 %"));
}

// RG-686 : à chaque zoom, un clic sur un texte y met le curseur, et la case se coche.
#[test]
fn a_click_finds_its_line_at_every_zoom() {
    let lines = [
        ("grand titre", 0),
        ("accordéon", 1),
        ("tâche à faire", 2),
        ("puce dessous", 3),
        ("citation dedans", 4),
        ("let code = 1;", 5),
        ("dernière ligne", 6),
    ];
    let mut bench = Bench::of(NOTE);
    let plain = bench.painted_at("dernière ligne").expect("a painted line");
    for zoom in [50, 100, 250] {
        bench.write_again(NOTE);
        bench.set_zoom(zoom);
        for (text, line) in lines {
            // À 250 %, tout ne tient pas dans la fenêtre.
            bench.put_cursor(line, 0);
            bench.note().editor.show_cursor();
            bench.harness.run_steps(4);
            let place = bench.painted_at(text).expect("a painted line");
            assert!(bench.editor().contains(place.center()), "{zoom} {text}");
            bench.click_at(place.center());
            // Le clic suivant ne doit pas faire un double-clic.
            bench.harness.run_steps(20);
            let cursor = bench.cursor();
            assert_eq!(cursor.line, line, "{zoom} {text}");
            assert!(cursor.at > 0 && cursor.at < text.len(), "{zoom} {text}");
        }
        let last = bench.painted_at("dernière ligne").expect("a painted line");
        let ratio = last.height() / plain.height();
        let wanted = f32::from(zoom) / 100.0;
        assert!((ratio / wanted - 1.0).abs() < 0.1, "{zoom} {ratio}");
        bench.put_cursor(2, 0);
        bench.note().editor.show_cursor();
        bench.harness.run_steps(4);
        let task = bench.harness.get_by_role(Role::CheckBox).rect().center();
        bench.click_at(task);
        assert!(bench.body().contains("- [x] tâche"), "{zoom}");
    }
}

// RG-686 : les retraits laissent la place au texte.
#[test]
fn margins_grow_less_than_the_text() {
    let mut bench = Bench::of(NOTE);
    let left = |bench: &Bench| {
        let line = bench.painted_at("puce dessous").expect("a painted line");
        let title = bench.painted_at("grand titre").expect("a painted line");
        line.left() - title.left()
    };
    let plain = left(&bench);
    bench.set_zoom(200);
    assert!((left(&bench) / plain - 1.3).abs() < 0.05);
    bench.set_zoom(50);
    assert!((left(&bench) / plain - 0.5).abs() < 0.05);
}

// RG-689 : la ligne sous la souris y reste, sinon celle du curseur.
#[test]
fn the_line_i_read_stays_in_place() {
    let mut bench = Bench::of(&long_note());
    let at = bench.editor().center();
    bench.scroll(at, -2000.0);
    // Le centre d'une ligne : entre deux, aucune n'est sous la souris.
    let line = bench.line_at(at.y).or(bench.line_at(at.y + 8.0));
    let line = line.expect("a line near the pointer");
    let at = pos2(
        at.x,
        bench.painted_at(&line).expect("a painted line").center().y,
    );
    for delta in [
        1.0, 1.0, 1.0, 1.0, 1.0, -1.0, -1.0, -1.0, -1.0, -1.0, -1.0, -1.0,
    ] {
        bench.turn_with_ctrl(at, MouseWheelUnit::Line, delta);
        bench.harness.run_steps(3);
        let found = bench.line_at(at.y);
        assert_eq!(found.as_deref(), Some(&*line), "{}", bench.zoom());
    }
    bench.press(CTRL, Key::Num0);
    let target = line;
    let place = bench.painted_at(&target).expect("a painted line");
    bench.click_at(place.center());
    for _ in 0..8 {
        bench.press(CTRL, Key::Plus);
        let found = bench.painted_at(&target).expect("still on screen");
        assert!((found.top() - place.top()).abs() < 4.0);
    }
}

// Une fenêtre trop petite arrêtait l'appli : la barre de défilement n'avait plus de hauteur.
#[test]
fn a_tiny_window_does_not_stop_the_app() {
    for zoom in [50, 100, 250] {
        for height in [1.0, 20.0, 45.0, 60.0, 75.0, 90.0, 110.0, 150.0] {
            let mut bench = Bench::of(&format!("{NOTE}{}", long_note()));
            bench.set_zoom(zoom);
            let tool = bench.harness.into_tool();
            let window = WindowBuilder::new().size(300.0, height).with_emojis();
            let mut harness = window.build(tool, |ui, tool: &mut NotepadTool| {
                tool.ui(ui, Language::French);
            });
            harness.run_steps(4);
        }
    }
}

// RG-686 : le bloc agrandi et le code source suivent aussi.
#[test]
fn the_other_views_follow_the_zoom() {
    let mut bench = Bench::of("```\nlet code = 1;\n```\n");
    bench.click("Agrandir");
    let plain = bench.painted_at("let code = 1;").expect("code").height();
    bench.press(CTRL, Key::Plus);
    assert_eq!(bench.zoom(), 110);
    bench.set_zoom(200);
    let large = bench.painted_at("let code = 1;").expect("code").height();
    assert!((large / plain - 2.0).abs() < 0.15);
}

// RG-686 : la sélection à la souris, et la flèche d'un accordéon.
#[test]
fn selecting_and_folding_work_at_every_zoom() {
    for zoom in [50, 250] {
        let mut bench = Bench::of(NOTE);
        bench.set_zoom(zoom);
        let title = bench.painted_at("grand titre").expect("a painted line");
        let y = title.center().y;
        bench.drag(pos2(title.left() + 1.0, y), pos2(title.right() + 4.0, y));
        assert_eq!(bench.selected(), "grand titre", "{zoom}");
        let (arrow, text) = (bench.rect("Replier : accordéon"), "accordéon");
        let text = bench.painted_at(text).expect("a painted line");
        // Juste avant le titre, à sa hauteur.
        assert!(arrow.right() <= text.left() + 1.0, "{zoom}");
        assert!(text.y_range().contains(arrow.center().y), "{zoom}");
        bench.click_at(arrow.center());
        assert!(!bench.shown().iter().any(|line| line == "puce dessous"));
    }
}

// RG-685 : sur un bloc qui défile, `Ctrl` + molette zoome sans le faire défiler.
#[test]
fn the_wheel_zooms_over_a_code_block() {
    let code: String = (0..60).map(|line| format!("code {line}\n")).collect();
    let mut bench = Bench::of(&format!("avant\n```lines=10\n{code}```\n"));
    let at = bench.painted_at("code 4").expect("code").center();
    bench.turn_with_ctrl(at, MouseWheelUnit::Line, 1.0);
    assert_eq!(bench.zoom(), 110);
    assert!(bench.painted_at("code 0").is_some());
    bench.scroll(at, -200.0);
    assert_eq!(bench.zoom(), 110);
    assert!(bench.painted_at("code 0").is_none());
}

// RG-689 : loin dans une note de 1 Mo, dont presque aucune ligne n'a été affichée.
#[test]
fn a_large_note_stays_in_place() {
    let text: String = (0..100_000).map(|line| format!("ligne {line}\n")).collect();
    let mut bench = Bench::of(&text);
    let middle = bench.editor().center();
    bench.scroll(middle, -1_000_000.0);
    let line = bench.line_at(middle.y).or(bench.line_at(middle.y + 8.0));
    let line = line.expect("a line near the pointer");
    let place = bench.painted_at(&line).expect("a painted line");
    for delta in [1.0, 1.0, 1.0, -1.0, -1.0, -1.0, -1.0] {
        bench.turn_with_ctrl(
            pos2(middle.x, place.center().y),
            MouseWheelUnit::Line,
            delta,
        );
        assert_eq!(bench.line_at(place.center().y).as_ref(), Some(&line));
    }
}
