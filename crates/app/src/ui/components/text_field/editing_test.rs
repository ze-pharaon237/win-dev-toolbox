//! Ce que fait le champ modifiable, au clavier et à la souris (RG-630 à RG-632).

use eframe::egui::{
    Event, ImeEvent, Key, Modifiers, OutputCommand, PointerButton, Pos2, accesskit::Role, vec2,
};

use egui_kittest::kittest::{NodeT, Queryable};

use super::*;
use crate::{
    core::i18n::{Language, MEGABYTE},
    test_bench::{ToolWindow, WindowBuilder},
};

#[derive(Clone, Copy, Default)]
struct Look {
    is_single_line: bool,
    keeps_lines: bool,
    is_masked: bool,
    has_numbers: bool,
}

struct Page {
    field: TextField,
    look: Look,
}

fn id() -> Id {
    Id::unique("editing_test")
}

fn window(text: &str, look: Look) -> ToolWindow<Page> {
    let mut field = TextField::default();
    field.set(text.to_owned());
    // Un gros texte est à rendre modifiable (RG-125).
    field.set_lock(Some(false));
    let mut window = WindowBuilder::new().size(500.0, 300.0).build(
        Page { field, look },
        |ui, page: &mut Page| {
            let title = ui.label("Champ").id;
            let options = Options {
                is_single_line: page.look.is_single_line,
                keeps_lines: page.look.keeps_lines,
                is_masked: page.look.is_masked,
                has_numbers: page.look.has_numbers,
                ..Options::new(
                    id(),
                    title,
                    "Champ",
                    &Language::French.texts().fields,
                    20 * MEGABYTE,
                )
            };
            page.field.show(ui, &options);
        },
    );
    window.ctx.memory_mut(|memory| memory.request_focus(id()));
    window.draw();
    window
}

fn press(window: &mut ToolWindow<Page>, modifiers: Modifiers, key: Key) {
    window.key_press_modifiers(modifiers, key);
    window.draw();
}

fn write(window: &mut ToolWindow<Page>, text: &str) {
    window.event(Event::Text(text.to_owned()));
    window.draw();
}

/// Une autre action pour `Ctrl` + `Z`.
fn pause(window: &mut ToolWindow<Page>) {
    window.run_steps(25);
}

fn text(window: &ToolWindow<Page>) -> &str {
    window.state().field.text()
}

fn selected(window: &ToolWindow<Page>) -> &str {
    let field = &window.state().field;
    &field.text()[field.selected()]
}

fn copied(window: &ToolWindow<Page>) -> Option<String> {
    let commands = &window.output().platform_output.commands;
    commands.iter().find_map(|command| match command {
        OutputCommand::CopyText(text) => Some(text.clone()),
        _ => None,
    })
}

const NONE: Modifiers = Modifiers::NONE;
const SHIFT: Modifiers = Modifiers::SHIFT;
const CTRL: Modifiers = Modifiers::COMMAND;

#[test]
fn the_keyboard_moves_selects_and_erases() {
    let mut window = window("un deux\r\ntrois é", Look::default());
    press(&mut window, CTRL, Key::ArrowRight);
    write(&mut window, "X");
    assert_eq!(text(&window), "un Xdeux\r\ntrois é");
    press(&mut window, NONE, Key::End);
    // La fin de ligne de Windows se passe et s'efface en une fois.
    press(&mut window, NONE, Key::ArrowRight);
    write(&mut window, "Y");
    assert_eq!(text(&window), "un Xdeux\r\nYtrois é");
    press(&mut window, NONE, Key::ArrowLeft);
    press(&mut window, NONE, Key::Backspace);
    assert_eq!(text(&window), "un XdeuxYtrois é");
    press(&mut window, CTRL | SHIFT, Key::End);
    assert_eq!(selected(&window), "Ytrois é");
    press(&mut window, SHIFT, Key::ArrowLeft);
    assert_eq!(selected(&window), "Ytrois ");
    press(&mut window, NONE, Key::Delete);
    assert_eq!(text(&window), "un Xdeuxé");
    press(&mut window, CTRL, Key::Backspace);
    assert_eq!(text(&window), "un é");
    press(&mut window, CTRL, Key::Home);
    press(&mut window, CTRL, Key::Delete);
    press(&mut window, NONE, Key::Enter);
    assert_eq!(text(&window), "\né");
    // Une flèche quitte la sélection du côté où elle va.
    press(&mut window, CTRL, Key::A);
    press(&mut window, NONE, Key::ArrowRight);
    write(&mut window, "z");
    assert_eq!(text(&window), "\néz");
}

// RG-629 : chaque action s'annule et se rétablit, sélection comprise.
#[test]
fn each_action_is_undone_and_redone() {
    let mut window = window("un deux", Look::default());
    press(&mut window, CTRL | SHIFT, Key::ArrowRight);
    write(&mut window, "1 ");
    pause(&mut window);
    window.event(Event::Paste("a\nb ".to_owned()));
    window.draw();
    pause(&mut window);
    press(&mut window, CTRL, Key::A);
    press(&mut window, NONE, Key::Delete);
    assert_eq!(text(&window), "");
    for expected in ["1 a\nb deux", "1 deux", "un deux", "un deux"] {
        press(&mut window, CTRL, Key::Z);
        assert_eq!(text(&window), expected);
    }
    assert_eq!(selected(&window), "un ");
    for expected in ["1 deux", "1 a\nb deux"] {
        press(&mut window, CTRL, Key::Y);
        assert_eq!(text(&window), expected);
    }
    press(&mut window, CTRL | SHIFT, Key::Z);
    assert_eq!(text(&window), "");
}

#[test]
fn the_selection_is_copied_and_cut() {
    let mut window = window("un deux", Look::default());
    press(&mut window, CTRL | SHIFT, Key::ArrowRight);
    window.event(Event::Copy);
    window.step();
    assert_eq!(copied(&window).as_deref(), Some("un "));
    window.event(Event::Cut);
    window.step();
    assert_eq!(copied(&window).as_deref(), Some("un "));
    assert_eq!(text(&window), "deux");
    // Sans sélection, rien n'est copié.
    window.event(Event::Copy);
    window.step();
    assert_eq!(copied(&window), None);
}

// RG-86 : un texte masqué ne part jamais dans le presse-papiers, et n'est écrit nulle part.
#[test]
fn a_masked_text_is_never_copied_nor_painted() {
    let look = Look {
        is_masked: true,
        is_single_line: true,
        ..Look::default()
    };
    let mut window = window("faux é secret", look);
    press(&mut window, CTRL, Key::A);
    window.event(Event::Copy);
    window.step();
    assert_eq!(copied(&window), None);
    let hidden = "•".repeat(13);
    assert!(window.painted().contains(&hidden));
    let field = window.get_by_role(Role::PasswordInput);
    assert_eq!(field.value().as_deref(), Some(hidden.as_str()));
    // Le curseur suit les lettres, pas les octets.
    press(&mut window, NONE, Key::End);
    for _ in 0..7 {
        press(&mut window, NONE, Key::ArrowLeft);
    }
    write(&mut window, "!");
    assert_eq!(text(&window), "faux é! secret");
}

// Les flèches suivent ce qui est à l'écran, et gardent leur colonne.
#[test]
fn the_cursor_follows_the_rows_of_the_screen() {
    let mut window = window(
        &format!("abcdef\nab\nabcdef\n{}", "x".repeat(100)),
        Look::default(),
    );
    for _ in 0..5 {
        press(&mut window, NONE, Key::ArrowRight);
    }
    press(&mut window, NONE, Key::ArrowDown);
    press(&mut window, NONE, Key::ArrowDown);
    write(&mut window, "|");
    assert_eq!(&text(&window)[..18], "abcdef\nab\nabcde|f\n");

    // `Fin` reste au bout de la rangée, même si la ligne continue dessous.
    press(&mut window, NONE, Key::ArrowDown);
    press(&mut window, NONE, Key::End);
    let end = window.state().field.selected().end;
    assert!((19..text(&window).len()).contains(&end), "{end}");
    press(&mut window, NONE, Key::End);
    assert_eq!(window.state().field.selected().end, end);
    press(&mut window, NONE, Key::Home);
    assert_eq!(window.state().field.selected().end, 18);
    press(&mut window, NONE, Key::ArrowDown);
    assert_eq!(window.state().field.selected().end, end);
    for _ in 0..9 {
        press(&mut window, NONE, Key::ArrowUp);
    }
    assert_eq!(window.state().field.selected().end, 0);
    press(&mut window, NONE, Key::PageDown);
    assert_eq!(window.state().field.selected().end, text(&window).len());
}

/// Au milieu de la lettre `column` de la rangée `row`.
fn at(window: &ToolWindow<Page>, row: usize, column: usize) -> Pos2 {
    let corner = window.get_by_role(Role::MultilineTextInput).rect().min;
    let font = TextStyle::Monospace.resolve(&window.ctx.global_style());
    let (letter, height) = window
        .ctx
        .fonts_mut(|fonts| (fonts.glyph_width(&font, '0'), fonts.row_height(&font)));
    corner + vec2((column as f32 + 0.3) * letter, (row as f32 + 0.5) * height)
}

#[test]
fn the_mouse_selects() {
    let mut window = window("un deux trois\nquatre", Look::default());
    let place = at(&window, 0, 5);
    window.click_at(place);
    write(&mut window, "|");
    assert_eq!(text(&window), "un de|ux trois\nquatre");
    press(&mut window, NONE, Key::Backspace);
    pause(&mut window);
    window.click_at(place);
    window.click_at(place);
    assert_eq!(selected(&window), "deux");
    window.click_at(place);
    assert_eq!(selected(&window), "un deux trois");

    pause(&mut window);
    window.drag_at(at(&window, 0, 3));
    window.step();
    window.hover_at(at(&window, 1, 2));
    window.step();
    window.drop_at(at(&window, 1, 2));
    window.draw();
    assert_eq!(selected(&window), "deux trois\nqu");

    // Un clic droit sur la sélection la garde. Ailleurs, il l'enlève.
    let inside = at(&window, 0, 6);
    window.click_with(inside, PointerButton::Secondary);
    assert_eq!(selected(&window), "deux trois\nqu");
    let copy = &Language::French.texts().fields.copy;
    window.click_at(window.center(copy));
    // Le champ a repris le clavier.
    assert!(window.ctx.memory(|memory| memory.has_focus(id())));
    let outside = at(&window, 0, 1);
    window.click_with(outside, PointerButton::Secondary);
    assert_eq!(selected(&window), "");
}

#[test]
fn a_single_line_stays_on_one_line_and_follows_the_cursor() {
    let look = Look {
        is_single_line: true,
        ..Look::default()
    };
    let mut window = window(&"a".repeat(200), look);
    press(&mut window, NONE, Key::End);
    window.event(Event::Paste("b\nc".to_owned()));
    window.draw();
    window.run_steps(20);
    assert!(text(&window).ends_with("ab c"));
    let field = window.get_by_role(Role::TextInput).rect();
    assert!(field.left() < 0.0, "{field:?}");
    // `Entrée` quitte le champ.
    press(&mut window, NONE, Key::Enter);
    assert!(!window.ctx.memory(|memory| memory.has_focus(id())));
    assert!(text(&window).ends_with("ab c"));
}

// Le panneau des emojis de Windows et les saisies composées.
#[test]
fn a_composed_text_replaces_itself_until_it_is_done() {
    let mut window = window("ab", Look::default());
    press(&mut window, NONE, Key::ArrowRight);
    let preedit = |text: &str| {
        Event::Ime(ImeEvent::Preedit {
            text: text.to_owned(),
            active_range_chars: None,
        })
    };
    for (event, expected) in [
        (preedit("^"), "a^b"),
        (preedit("ê"), "aêb"),
        (Event::Ime(ImeEvent::Commit("êt".to_owned())), "aêtb"),
        (Event::Ime(ImeEvent::Commit("é".to_owned())), "aêtéb"),
        // Rien n'est en cours : une saisie vide n'efface rien.
        (preedit(""), "aêtéb"),
    ] {
        window.event(event);
        window.draw();
        assert_eq!(text(&window), expected);
    }
}

/// Les textes dessinés, en octets, et leur nombre.
fn drawn(window: &ToolWindow<Page>) -> (usize, usize) {
    let texts = window.painted();
    (texts.iter().map(String::len).sum(), texts.len())
}

// RG-630, RG-631 : quelle que soit la forme du texte, seul ce qui se voit est mis en page. Une frappe au
// début, au milieu et à la fin s'écrit au bon endroit.
#[test]
fn only_the_visible_rows_of_a_large_text_are_laid_out() {
    let lines = "  \"clé\": \"faux\",\n".repeat(60_000);
    let single = "0123456789".repeat(100_000);
    for (large, keeps_lines) in [
        (&lines, false),
        (&single, false),
        (&lines, true),
        (&single, true),
    ] {
        let look = Look {
            keeps_lines,
            has_numbers: true,
            ..Look::default()
        };
        let mut window = window(large, look);
        for (key, place) in [(Key::Home, 0), (Key::End, large.len() + 1)] {
            press(&mut window, CTRL, key);
            write(&mut window, "é");
            window.run_steps(30);
            let written = &text(&window)[place + usize::from(place > 0)..];
            assert!(written.starts_with('é'), "{key:?}");
            let (bytes, count) = drawn(&window);
            assert!(bytes < 10_000 && count < 80, "{bytes} {count}");
            // Le curseur est à l'écran.
            let cursor = window
                .output()
                .platform_output
                .ime
                .expect("a cursor")
                .cursor_rect;
            assert!(
                window.ctx.content_rect().contains(cursor.center()),
                "{cursor:?}"
            );
        }
        // Rien n'a bougé ailleurs.
        assert_eq!(text(&window).len(), large.len() + 4);
    }
}

// Une technologie d'assistance lit le curseur et ce qui est affiché.
#[test]
fn a_screen_reader_knows_the_text_and_the_cursor() {
    let mut window = window(&format!("un\n{}", "x".repeat(100)), Look::default());
    press(&mut window, NONE, Key::ArrowDown);
    press(&mut window, NONE, Key::End);
    press(&mut window, SHIFT, Key::ArrowRight);
    let field = window.get_by_role(Role::MultilineTextInput);
    assert_eq!(field.value().as_deref(), Some(text(&window)));
    let node = field.accesskit_node();
    let selection = node.data().text_selection().expect("a selection");
    assert_ne!(selection.anchor, selection.focus);
    let runs = window
        .get_all_by_role(Role::TextRun)
        .filter_map(|run| run.value());
    let shown: String = runs.collect();
    // Le titre du champ est lu aussi.
    assert_eq!(
        shown.replace('\n', ""),
        format!("Champ{}", text(&window)).replace('\n', "")
    );
}
