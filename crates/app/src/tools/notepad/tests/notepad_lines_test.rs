//! Accordéons, tâches, puces et blocs de code, à la souris et au clavier (F-66, F-68, F-76).

use eframe::egui::{CursorIcon, Shape, epaint::RectShape};

use super::*;
use crate::{core::themes::NativeTheme, ui::theme};

const CLOSED: &str = "<details><summary>a</summary>\nb\n</details>\n";
const OPEN: &str = "<details open><summary>a</summary>\nb\n</details>\n";

impl Bench {
    /// La souris au-dessus d'un titre fait apparaître ses boutons (RG-384).
    fn hover_title(&mut self, title: &str) {
        let arrow = self.rect(title);
        self.harness.hover_at(arrow.center() + vec2(120.0, 0.0));
        self.harness.run_steps(3);
    }

    /// Un texte dessiné, qui n'est ni un bouton ni une ligne de la note.
    fn is_painted(&self, text: &str) -> bool {
        let shapes = &self.harness.output().shapes;
        shapes.iter().any(|shape| match &shape.shape {
            Shape::Text(shape) => shape.galley.text() == text,
            _ => false,
        })
    }

    /// Les cadres des accordéons, chacun après celui qui le contient.
    fn cards(&self) -> Vec<RectShape> {
        let edge = self.harness.ctx.global_style().visuals.window_stroke.color;
        let shapes = &self.harness.output().shapes;
        let cards = shapes.iter().filter_map(|shape| match &shape.shape {
            Shape::Rect(rect) => Some(rect.clone()),
            _ => None,
        });
        let is_card = |card: &RectShape| card.stroke.color == edge && card.corner_radius.nw == 6;
        let editor = self.editor();
        let cards = cards.filter(|card| is_card(card) && editor.contains_rect(card.rect));
        cards
            .filter(|card| card.rect.width() < editor.width() - 4.0)
            .collect()
    }

    /// Le cadre de l'élément déplacé (RG-396) : le seul trait de cette couleur et de cette largeur.
    fn is_framed(&self) -> bool {
        let color = self.harness.ctx.global_style().visuals.selection.bg_fill;
        let shapes = &self.harness.output().shapes;
        shapes.iter().any(|shape| match &shape.shape {
            Shape::Rect(rect) => rect.stroke.color == color && rect.stroke.width == 2.0,
            _ => false,
        })
    }

    fn click_center(&mut self, name: &str) -> Pos2 {
        let place = self.rect(name).center();
        self.click_at(place);
        place
    }
}

// RG-323, RG-324 : de la première à la dernière ligne, à travers tous les types et trois niveaux.
#[test]
fn the_mouse_selects_across_every_kind_of_line() {
    let body = "\
haut
<details open><summary>titre</summary>
- [ ] tâche
  - puce
```
code
```
</details>
bas
";
    let mut bench = Bench::of(body);
    let shown = ["haut", "titre", "tâche", "puce", "code", "bas"];
    assert_eq!(bench.shown(), shown);
    let top = bench.row(0, 0.0);
    // Au bout de la dernière ligne, cherchée depuis le bas.
    bench.press(CTRL, Key::End);
    let bottom = bench.harness.output().platform_output.ime;
    let bottom = bottom.expect("a cursor").cursor_rect.center();
    bench.drag(top, bottom);
    assert_eq!(bench.selected(), shown.join("\n"));
    let copied = bench.copied_by(Input::Copy).expect("a text");
    assert_eq!(
        copied,
        "haut\ntitre\n  - [ ] tâche\n    - puce\n  code\nbas"
    );
    // Collée à la place, la note est la même.
    bench.paste(&copied);
    assert_eq!(bench.body(), body);
}

// RG-337, RG-392 : toute la marge du titre, soit 30 pixels sur 36, et pas le texte à côté.
#[test]
fn the_whole_margin_folds_an_accordion() {
    let mut bench = Bench::of(&format!("{OPEN}c\n"));
    let arrow = bench.rect("Replier : a");
    assert!(arrow.width() >= 30.0 && arrow.height() >= 28.0, "{arrow:?}");
    bench.click_at(arrow.left_bottom() + vec2(1.0, -1.0));
    assert_eq!(bench.body(), format!("{CLOSED}c\n"));
    assert_eq!(bench.shown(), ["a", "c"]);
    assert!(bench.is_painted("1 ligne"));
    bench.click_at(arrow.right_top() + vec2(-1.0, 1.0));
    assert_eq!(bench.body(), format!("{OPEN}c\n"));
    assert!(!bench.is_painted("1 ligne"));
    bench.click_at(arrow.right_center() + vec2(2.0, 0.0));
    assert_eq!(bench.body(), format!("{OPEN}c\n"));
    assert_eq!(bench.cursor(), Place::new(0, 0));
    // Le clavier est resté à la note.
    bench.type_text("X");
    assert!(bench.body().contains(">Xa<"));
}

// RG-339, RG-392
#[test]
fn a_box_checks_its_task() {
    let mut bench = Bench::of("- [ ] **un**\n  - [ ] deux\n");
    bench.harness.get_by_label("2 à faire");
    let place = bench.rect("un");
    assert!(place.width() >= 28.0 && place.height() >= 28.0, "{place:?}");
    bench.click_at(place.left_top() + vec2(1.0, 1.0));
    assert_eq!(bench.body(), "- [x] **un**\n  - [ ] deux\n");
    bench.harness.get_by_label("1 à faire");
    // Juste à côté de la zone, c'est le texte.
    bench.click_at(place.right_center() + vec2(2.0, 0.0));
    assert!(bench.body().starts_with("- [x]"));
    bench.press(CTRL, Key::Z);
    assert!(bench.body().starts_with("- [ ]"));
}

// RG-334, RG-335, RG-336 : une liste entière au clavier.
#[test]
fn a_list_is_written_with_the_keyboard() {
    let mut bench = Bench::new("");
    bench.type_text("[] un");
    bench.press(Modifiers::NONE, Key::Enter);
    bench.press(Modifiers::NONE, Key::Tab);
    bench.type_text("deux");
    bench.press(Modifiers::NONE, Key::Enter);
    bench.press(Modifiers::SHIFT, Key::Tab);
    bench.type_text("trois");
    bench.press(Modifiers::NONE, Key::Enter);
    bench.press(Modifiers::NONE, Key::Enter);
    bench.type_text(">> titre");
    bench.press(Modifiers::NONE, Key::Enter);
    bench.type_text("- puce");
    let expected = "\
- [ ] un
  - [ ] deux
- [ ] trois
<details open><summary>titre</summary>
- puce
</details>
";
    assert_eq!(bench.body(), expected);
    // RG-336 : `Ctrl` + `Z` rend les caractères tapés.
    let mut bench = Bench::new("");
    bench.type_text(">> ");
    bench.press(CTRL, Key::Z);
    assert_eq!(bench.text(), ">> ");
}

// RG-383, RG-392 : une seule ligne, même après deux clics. La note finit par un accordéon replié.
#[test]
fn a_click_below_the_note_writes_there() {
    let mut bench = Bench::of(CLOSED);
    let below = bench.editor().center_bottom() - vec2(0.0, 30.0);
    bench.click_at(below);
    bench.click_at(below);
    assert_eq!(bench.body(), format!("{CLOSED}\n"));
    bench.type_text("X");
    assert_eq!(bench.body(), format!("{CLOSED}X\n"));
    // Dans une longue note aussi, il reste de quoi cliquer.
    let mut bench = Bench::of(&"ligne\n".repeat(200));
    bench.press(CTRL, Key::End);
    let below = bench.editor().center_bottom() - vec2(0.0, 10.0);
    bench.click_at(below);
    assert_eq!(bench.cursor(), Place::new(200, 0));
}

// RG-383 : pour egui, `Espace` et `Entrée` valent un clic. Ils ne doivent rien faire là où est la souris.
#[test]
fn a_key_is_never_a_click_below_the_note() {
    let mut bench = Bench::of("\nfin\n");
    let below = bench.editor().center_bottom() - vec2(0.0, 30.0);
    bench.harness.hover_at(below);
    bench.type_text("[] a b");
    bench.press(Modifiers::NONE, Key::Enter);
    bench.type_text("c d");
    assert_eq!(bench.body(), "- [ ] a b\n- [ ] c d\nfin\n");
    let mut bench = Bench::of("\nfin\n");
    bench.harness.hover_at(below);
    bench.type_text(">> a b");
    bench.press(Modifiers::NONE, Key::Enter);
    for letter in ["{", "[", "|", "\\", "@", "#"] {
        bench.type_text(letter);
        bench.type_text(" ");
    }
    assert_eq!(bench.shown(), ["a b", "{ [ | \\ @ # ", "fin"]);
}

// RG-384, RG-385, RG-396 : sans bouger la souris, c'est toujours le même accordéon.
#[test]
fn the_buttons_of_a_title_move_the_same_accordion() {
    let mut bench = Bench::of(&format!("1\n2\n{OPEN}3\n"));
    assert!(!bench.has("Monter"));
    bench.hover_title("Replier : a");
    let place = bench.click_center("Monter");
    assert_eq!(bench.body(), format!("1\n{OPEN}2\n3\n"));
    bench.click_at(place);
    assert_eq!(bench.body(), format!("{OPEN}1\n2\n3\n"));
    assert_eq!(bench.cursor(), Place::new(0, 1));
    // Au premier rang, rien, même s'il y a autre chose sous la souris.
    let before = bench.body();
    bench.click_at(place);
    assert_eq!((bench.body(), bench.cursor()), (before, Place::new(0, 1)));
    let line = bench.note().editor.top_line();
    assert_eq!(line, 0);
    // La souris bouge : un clic revient à ce qui est dessous.
    bench.click_at(place + vec2(-200.0, 0.0));
    assert_ne!(bench.cursor(), Place::new(0, 1));
}

// Au même niveau, les cadres ont le même fond et la même hauteur, même le dernier de la note. Un cadre
// dans un autre a un autre fond.
#[test]
fn accordions_of_a_level_look_the_same() {
    let inside = OPEN.replace("a<", "c<");
    let outside = format!("<details open><summary>a</summary>\n{inside}{inside}</details>\n");
    for (body, fills) in [
        (OPEN.repeat(3), vec![0, 0, 0]),
        (CLOSED.repeat(3), vec![0, 0, 0]),
        (outside.repeat(2), vec![0, 1, 1, 0, 1, 1]),
    ] {
        let bench = Bench::of(&body);
        let cards = bench.cards();
        let colors: Vec<_> = cards.iter().map(|card| card.fill).collect();
        let expected: Vec<_> = fills.iter().map(|at| colors[*at]).collect();
        assert_eq!(colors, expected, "{body}");
        assert!(fills.iter().all(|at| *at == 0) || colors[0] != colors[1]);
        for level in [0, 1] {
            let same = cards.iter().zip(&fills).filter(|(_, at)| **at == level);
            let heights: Vec<f32> = same.map(|(card, _)| card.rect.height()).collect();
            let is_same = |height: &f32| (height - heights[0]).abs() < 0.5;
            assert!(heights.iter().all(is_same), "{body} {heights:?}");
        }
    }
}

// RG-383 : juste sous le cadre du dernier accordéon, c'est déjà le dessous de la note.
#[test]
fn the_last_card_ends_with_its_content() {
    let mut bench = Bench::of(OPEN);
    let card = bench.cards()[0].rect;
    bench.click_at(card.center_bottom() - vec2(0.0, 1.0));
    assert_eq!((bench.body(), bench.cursor().line), (OPEN.to_owned(), 1));
    bench.click_at(card.center_bottom() + vec2(0.0, 8.0));
    assert_eq!(bench.body(), format!("{OPEN}\n"));
}

// RG-385, RG-396 : replié, à chaque rang. Il est encadré jusqu'à ce que je fasse autre chose.
#[test]
fn a_moved_accordion_is_framed_at_every_rank() {
    let mut bench = Bench::of(&format!("{CLOSED}1\n2\n3\n"));
    let start = bench.body();
    bench.hover_title("Déplier : a");
    assert!(!bench.is_framed());
    let place = bench.click_center("Descendre");
    for expected in [
        format!("1\n{CLOSED}2\n3\n"),
        format!("1\n2\n{CLOSED}3\n"),
        format!("1\n2\n3\n{CLOSED}"),
    ] {
        assert_eq!(bench.body(), expected);
        assert!(bench.is_framed());
        assert!(bench.shown().contains(&"a".to_owned()));
        bench.click_at(place);
    }
    // Un clic de trop au dernier rang ne change rien.
    assert_eq!(bench.body(), format!("1\n2\n3\n{CLOSED}"));
    for _ in 0..3 {
        bench.press(CTRL, Key::Z);
    }
    assert_eq!(bench.body(), start);
    bench.press(Modifiers::ALT, Key::ArrowDown);
    assert!(bench.is_framed());
    bench.type_text("X");
    assert!(!bench.is_framed());
}

// RG-396 : un autre accordéon passe sous la souris. Les boutons et les clics restent au premier.
#[test]
fn the_buttons_follow_the_moved_accordion() {
    let closed = |name: &str| format!("<details><summary>{name}</summary>\nb\n</details>\n");
    let [a, b, c] = ["a", "b", "c"].map(closed);
    let mut bench = Bench::of(&format!("{a}{b}{c}"));
    bench.hover_title("Déplier : a");
    let place = bench.click_center("Descendre");
    assert_eq!(bench.body(), format!("{b}{a}{c}"));
    let is_beside = |bench: &Bench, title: &str| {
        let title = bench.rect(&format!("Déplier : {title}"));
        (title.center().y - bench.rect("Descendre").center().y).abs() < 4.0
    };
    assert!(is_beside(&bench, "a"));
    bench.click_at(place);
    assert_eq!(bench.body(), format!("{b}{c}{a}"));
    // La souris bouge un peu : c'est de nouveau celui qui est dessous.
    bench.harness.hover_at(place + vec2(2.0, 0.0));
    bench.harness.run_steps(3);
    assert!(is_beside(&bench, "b"));
    bench.click_center("Descendre");
    assert_eq!(bench.body(), format!("{c}{b}{a}"));
}

// RG-392 : la main sur ce qui se clique, le curseur de texte ailleurs dans la note.
#[test]
fn the_pointer_shows_what_can_be_clicked() {
    let closed = |name: &str| format!("<details><summary>{name}</summary>\nx\n</details>\n");
    let (a, b) = (closed("a"), closed("b"));
    let mut bench = Bench::of(&format!("{a}{b}- [ ] tâche\n```\ncode\n```\nfin\n"));
    let cursor_at = |bench: &mut Bench, place: Pos2| {
        bench.harness.hover_at(place);
        bench.harness.run_steps(3);
        bench.harness.output().platform_output.cursor_icon
    };
    bench.hover_title("Déplier : a");
    for (name, expected) in [
        ("Déplier : a", CursorIcon::PointingHand),
        ("Descendre", CursorIcon::PointingHand),
        ("Supprimer l'accordéon", CursorIcon::PointingHand),
        // Grisé : le premier ne monte pas.
        ("Monter", CursorIcon::Default),
        ("tâche", CursorIcon::PointingHand),
        ("Copier", CursorIcon::PointingHand),
        ("Agrandir", CursorIcon::PointingHand),
    ] {
        let place = bench.rect(name).center();
        assert_eq!(cursor_at(&mut bench, place), expected, "{name}");
        if name == "Monter" {
            let title = place - vec2(200.0, 0.0);
            assert_eq!(cursor_at(&mut bench, title), CursorIcon::Text);
        }
    }
    // RG-396 : sans bouger la souris, un clic déplace encore, puis plus rien au dernier rang.
    let mut bench = Bench::of(&format!("{a}{b}{}", closed("c")));
    bench.hover_title("Déplier : a");
    let place = bench.click_center("Descendre");
    let cursor = |bench: &Bench| bench.harness.output().platform_output.cursor_icon;
    assert_eq!(cursor(&bench), CursorIcon::PointingHand);
    bench.click_at(place);
    assert_eq!(cursor(&bench), CursorIcon::Default);
}

// RG-386 : le message propose « Annuler », tant que rien d'autre n'a changé.
#[test]
fn a_removed_accordion_can_be_restored() {
    let before = format!("1\n{CLOSED}2\n");
    let mut bench = Bench::of(&before);
    bench.hover_title("Déplier : a");
    bench.click_center("Supprimer l'accordéon");
    assert_eq!(bench.body(), "1\n2\n");
    bench.click("Annuler");
    assert_eq!(bench.body(), before);
    assert!(!bench.has("Annuler"));

    bench.hover_title("Déplier : a");
    bench.click_center("Supprimer l'accordéon");
    assert!(bench.has("Annuler"));
    bench.type_text("X");
    assert!(!bench.has("Annuler"));
    bench.press(CTRL, Key::Z);
    bench.press(CTRL, Key::Z);
    assert_eq!(bench.body(), before);
}

// RG-385, RG-396 : au clavier, jusqu'au bout d'une longue note. L'élément reste à l'écran.
#[test]
fn a_moved_line_stays_on_screen() {
    let mut bench = Bench::of(&format!("- X\n  - Y\n{}", "- z\n".repeat(60)));
    bench.put_cursor(0, 1);
    for _ in 0..60 {
        bench.press(Modifiers::ALT, Key::ArrowDown);
        assert!(bench.shown().contains(&"X".to_owned()));
    }
    assert_eq!(bench.cursor(), Place::new(60, 1));
    let before = bench.body();
    bench.press(Modifiers::ALT, Key::ArrowDown);
    assert_eq!(bench.body(), before);
    bench.press(Modifiers::ALT, Key::ArrowUp);
    assert_eq!(bench.cursor(), Place::new(59, 1));
}

// RG-671, RG-346 : un long bloc, ouvert, copié, puis réduit.
#[test]
fn a_long_block_is_cut_then_opened() {
    let code: Vec<String> = (1..=30).map(|line| format!("  ligne {line}")).collect();
    let mut bench = Bench::of(&format!("```java\n{}\n```\nfin\n", code.join("\n")));
    let has_line = |bench: &Bench, line: usize| bench.shown().contains(&code[line - 1]);
    assert!(has_line(&bench, 1) && !has_line(&bench, 21));
    let place = bench.rect("Copier").center();
    bench.button(place, PointerButton::Primary, true, Modifiers::NONE);
    bench.harness.event(Input::PointerButton {
        pos: place,
        button: PointerButton::Primary,
        pressed: false,
        modifiers: Modifiers::NONE,
    });
    bench.harness.step();
    let commands = &bench.harness.output().platform_output.commands;
    assert!(commands.contains(&OutputCommand::CopyText(code.join("\n"))));
    // Sous le bloc : le code ne défile pas.
    let bottom = bench.editor().center_bottom() - vec2(0.0, 4.0);
    bench.scroll(bottom, -2000.0);
    bench.click("Tout afficher (30 lignes)");
    let bottom = bench.editor().center();
    bench.scroll(bottom, -2000.0);
    assert!(has_line(&bench, 30));
    bench.click("Réduire");
    assert!(!has_line(&bench, 30));
}

// Tout se place dans la largeur, même au dixième niveau et à la taille minimale de la fenêtre.
#[test]
fn deep_levels_stay_inside_the_editor() {
    let open: String = (0..9)
        .map(|level| format!("<details open><summary>n{level}</summary>\n"))
        .collect();
    let mut bench = Bench::of(&format!("{open}- [ ] fond\n"));
    let editor = bench.editor();
    for name in ["Replier : n8", "fond"] {
        let place = bench.rect(name);
        assert!(editor.contains_rect(place), "{name} {place:?} {editor:?}");
    }
    bench.click_center("fond");
    assert!(bench.body().contains("- [x] fond"));
}

// RG-438 : une citation continue avec `Entrée`, et s'arrête sur une ligne vide.
#[test]
fn a_quote_is_written_with_the_keyboard() {
    let mut bench = Bench::new("");
    bench.type_text("> un");
    bench.press(Modifiers::NONE, Key::Enter);
    bench.type_text("deux");
    bench.press(Modifiers::NONE, Key::Enter);
    bench.press(Modifiers::NONE, Key::Enter);
    bench.type_text("suite");
    assert_eq!(bench.body(), "> un\n> deux\nsuite\n");
    bench.click("Citation");
    assert_eq!(bench.body(), "> un\n> deux\n> suite\n");
}

// RG-616 : un fond sur deux quand ils sont imbriqués, chacun avec sa couleur du thème.
#[test]
fn nested_accordions_have_their_own_colors() {
    let open = "<details open><summary>a</summary>\n".repeat(3);
    let close = "</details>\n".repeat(3);
    let mut bench = Bench::of(&format!("{open}b\n{close}"));
    let source = NativeTheme::Dark.source();
    let (start, accordion) = source.split_once("[accordion]").expect("a section");
    let accordion = accordion
        .replacen("fill = \"#16181d\"", "fill = \"#010101\"", 1)
        .replacen("nested_fill = \"#1f2229\"", "nested_fill = \"#020202\"", 1);
    let source = format!("{start}[accordion]{accordion}");
    bench.harness.ctx.set_theme(eframe::egui::Theme::Dark);
    theme::show_instead(&bench.harness.ctx, Some(&source));
    bench.harness.run_steps(3);
    let fills: Vec<_> = bench.cards().iter().map(|card| card.fill).collect();
    let [first, second] = [[1; 3], [2; 3]].map(theme::color);
    assert_eq!(fills, [first, second, first]);
}

// fix-0004 : la barre d'une citation s'arrête à son texte, et ne sort pas du cadre de l'accordéon.
#[test]
fn the_bar_of_a_quote_ends_with_its_text() {
    for depth in 1..=3 {
        let open = "<details open><summary>a</summary>\n".repeat(depth);
        let close = "</details>\n".repeat(depth);
        let bench = Bench::of(&format!("{open}> un\n> deux\n{close}suite\n"));
        let shapes = &bench.harness.output().shapes;
        let bars: Vec<Rect> = shapes
            .iter()
            .filter_map(|shape| match &shape.shape {
                Shape::Rect(RectShape { rect, .. }) if (rect.width() - 3.0).abs() < 0.1 => {
                    Some(*rect)
                }
                _ => None,
            })
            .collect();
        let text = shapes.iter().find_map(|shape| match &shape.shape {
            Shape::Text(text) if text.galley.text() == "deux" => {
                Some(Rect::from_min_size(text.pos, text.galley.size()))
            }
            _ => None,
        });
        let text = text.expect("a painted quote");
        let [first, last] = bars[..] else {
            panic!("{depth} {bars:?}");
        };
        // RG-438 : toujours sans coupure entre deux lignes.
        assert!((first.bottom() - last.top()).abs() < 0.1, "{bars:?}");
        assert!(
            (last.bottom() - text.bottom()).abs() < 0.1,
            "{last:?} {text:?}"
        );
    }
}
