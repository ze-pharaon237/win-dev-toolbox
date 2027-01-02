use std::{
    ops::{Deref, DerefMut},
    path::PathBuf,
    sync::atomic::{AtomicBool, Ordering},
    thread,
};

use eframe::egui::{
    Event as Input, Key, Modifiers, MouseWheelSource, MouseWheelUnit, OutputCommand, PointerButton,
    Pos2, Rect, ScrollArea, Shape, TouchPhase, ViewportCommand, ViewportId, accesskit::Role, pos2,
    vec2,
};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_phosphor::regular as icons;

use super::{
    domain::{
        copied_text::whole,
        markdown,
        random_test::Random,
        text::{
            note_text::Place,
            style::{Formatting, Highlight, Size, Style, TextColor},
        },
        written_test::{assert_levels, lines, written},
    },
    *,
};
use crate::{
    system::folder::AppFolder,
    test_bench::{Drawn, TestFolder, ToolWindow, WindowBuilder, logger, show_all_settings},
    ui::theme,
};

#[path = "notepad_bar_test.rs"]
mod notepad_bar_test;
#[path = "notepad_block_scroll_test.rs"]
mod notepad_block_scroll_test;
#[path = "notepad_code_test.rs"]
mod notepad_code_test;
#[path = "notepad_days_order_test.rs"]
mod notepad_days_order_test;
#[path = "notepad_drop_test.rs"]
mod notepad_drop_test;
#[path = "notepad_encryption_test.rs"]
mod notepad_encryption_test;
#[path = "notepad_export_test.rs"]
mod notepad_export_test;
#[path = "notepad_identity_test.rs"]
mod notepad_identity_test;
#[path = "notepad_import_test.rs"]
mod notepad_import_test;
#[path = "notepad_lines_test.rs"]
mod notepad_lines_test;
#[path = "notepad_links_test.rs"]
mod notepad_links_test;
#[path = "notepad_list_test.rs"]
mod notepad_list_test;
#[path = "notepad_manual_saving_test.rs"]
mod notepad_manual_saving_test;
#[path = "notepad_memory_test.rs"]
mod notepad_memory_test;
#[path = "notepad_notes_test.rs"]
mod notepad_notes_test;
#[path = "notepad_open_test.rs"]
mod notepad_open_test;
#[path = "notepad_saving_test.rs"]
mod notepad_saving_test;
#[path = "notepad_search_test.rs"]
mod notepad_search_test;
#[path = "notepad_settings_test.rs"]
mod notepad_settings_test;
#[path = "notepad_shortcuts_test.rs"]
mod notepad_shortcuts_test;
#[path = "notepad_source_test.rs"]
mod notepad_source_test;
#[path = "notepad_styles_test.rs"]
mod notepad_styles_test;
#[path = "notepad_views_test.rs"]
mod notepad_views_test;
#[path = "notepad_zoom_test.rs"]
mod notepad_zoom_test;

/// La place des numéros de ligne, jusqu'à 99 lignes (RG-581).
const NUMBERS: f32 = 29.3;
/// Le temps d'une image, en secondes.
const STEP: f32 = 0.05;
/// Windows envoie toujours les deux ensemble.
const CTRL: Modifiers = Modifiers {
    ctrl: true,
    command: true,
    ..Modifiers::NONE
};

/// L'outil seul, dans la place que lui laisse l'appli à sa taille minimale (RG-04).
struct Bench {
    harness: ToolWindow<NotepadTool>,
}

// `Deref` : ce que `Bench` n'a pas est cherché dans le banc commun.
impl Deref for Bench {
    type Target = ToolWindow<NotepadTool>;
    fn deref(&self) -> &Self::Target {
        &self.harness
    }
}

impl DerefMut for Bench {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.harness
    }
}

impl Bench {
    /// Une nouvelle note, sans dossier : rien n'est écrit.
    fn new(text: &str) -> Self {
        let mut bench = Self::with(&AppFolder::new(None), Language::French, Arc::new(|| {}));
        bench.click("Nouvelle note");
        // Le panneau a ses propres tests, dans `notepad_notes_test.rs`.
        bench.click("Masquer les notes");
        if !text.is_empty() {
            bench.paste(text);
            bench.note().editing.move_to(Place::default(), false);
            bench.press(CTRL, Key::Home);
        }
        bench
    }

    fn with(folder: &AppFolder, language: Language, pause: Arc<dyn Fn() + Send + Sync>) -> Self {
        let tool = NotepadTool::with(logger(folder), folder.writable_root(), pause);
        let window = WindowBuilder::new()
            .step(STEP)
            .drawn(Drawn::Images(4))
            .with_emojis()
            // Une image par événement : un double-clic simulé dure plus longtemps qu'un vrai.
            .set_up(|ctx| {
                ctx.options_mut(|options| options.input_options.max_double_click_delay = 0.9);
            });
        let harness = window.build(tool, move |ui, tool: &mut NotepadTool| {
            tool.follow(ui.ctx());
            // Comme dans l'appli, où toute la page peut défiler.
            let page = ScrollArea::vertical().auto_shrink(false);
            page.show(ui, |ui| tool.ui(ui, language));
        });
        let mut bench = Self { harness };
        bench.wait(|tool| tool.list.is_some() && tool.reading.is_empty());
        bench.harness.run_steps(4);
        bench
    }

    /// Une note écrite comme dans son fichier.
    fn of(body: &str) -> Self {
        let mut bench = Self::new("");
        bench.write_again(body);
        bench
    }

    /// Remplace la note affichée et ferme les menus : plus rapide qu'un nouvel outil.
    fn write_again(&mut self, body: &str) {
        self.press(Modifiers::NONE, Key::Escape);
        self.note().editing = Editing::new(lines(body));
        self.note().editor = NoteEditor::at_line(0);
        self.note().counts = Counts::default();
        self.harness.run_steps(4);
    }

    /// La note, comme dans son fichier.
    fn body(&mut self) -> String {
        written(self.note().editing.text().lines())
    }

    fn cursor(&mut self) -> Place {
        self.note().editing.selection().cursor
    }

    fn put_cursor(&mut self, line: usize, at: usize) {
        self.note().editing.move_to(Place::new(line, at), false);
        self.harness.run_steps(2);
    }

    fn has(&self, name: &str) -> bool {
        self.harness.query_all_by_label(name).next().is_some()
    }

    fn rect(&self, name: &str) -> Rect {
        self.harness.get_by_label(name).rect()
    }

    /// Les lignes affichées.
    fn shown(&self) -> Vec<String> {
        let editor = self.harness.get_by_role(Role::MultilineTextInput);
        let text = editor.value().unwrap_or_default();
        text.split('\n').map(str::to_owned).collect()
    }

    /// Le thread de l'outil répond quand il veut.
    fn wait(&mut self, is_done: impl Fn(&NotepadTool) -> bool) {
        for _ in 0..5000 {
            if is_done(self.harness.state()) {
                return;
            }
            thread::sleep(Duration::from_millis(1));
            self.harness.run_steps(1);
        }
        panic!("never done");
    }

    fn note(&mut self) -> &mut OpenNote {
        self.harness.state_mut().note.as_mut().expect("a note")
    }

    fn text(&mut self) -> String {
        whole(self.note().editing.text())
    }

    fn selected(&mut self) -> String {
        let lines = self.note().editing.selected_lines();
        let lines: Vec<_> = lines.iter().map(|line| line.text().to_owned()).collect();
        lines.join("\n")
    }

    /// Les morceaux de la note qui ont cette mise en forme.
    fn formatted(&mut self, formatting: Formatting) -> Vec<String> {
        let mut found = Vec::new();
        for line in self.note().editing.text().lines() {
            for (range, style) in line.runs() {
                if formatting.is_in(style) {
                    found.push(line.text()[range].to_owned());
                }
            }
        }
        found
    }

    fn event(&mut self, event: Input) {
        self.harness.event(event);
        self.harness.run_steps(3);
    }

    /// Comme Windows : la touche, puis son caractère, dans la même image.
    fn type_text(&mut self, text: &str) {
        for letter in text.chars() {
            let name = match letter {
                ' ' => "Space".to_owned(),
                _ => letter.to_uppercase().to_string(),
            };
            let press = |pressed| {
                Key::from_name(&name).map(|key| Input::Key {
                    key,
                    physical_key: None,
                    pressed,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                })
            };
            let events = &mut self.harness.input_mut().events;
            events.extend(press(true));
            events.push(Input::Text(letter.to_string()));
            events.extend(press(false));
        }
        self.harness.run_steps(3);
    }

    fn paste(&mut self, text: &str) {
        self.event(Input::Paste(text.to_owned()));
    }

    fn press(&mut self, modifiers: Modifiers, key: Key) {
        self.harness.key_press_modifiers(modifiers, key);
        self.harness.run_steps(3);
    }

    fn editor(&self) -> Rect {
        self.harness.get_by_role(Role::MultilineTextInput).rect()
    }

    /// Le milieu d'une ligne de l'écran, dans une note sans titre ni grande taille.
    fn row(&self, row: usize, x: f32) -> Pos2 {
        let height = 24.0;
        self.editor().min + vec2(12.0 + NUMBERS + x, 6.0 + height * (row as f32 + 0.4))
    }

    fn button(&mut self, at: Pos2, button: PointerButton, pressed: bool, modifiers: Modifiers) {
        self.harness.hover_at(at);
        self.harness.event_modifiers(
            Input::PointerButton {
                pos: at,
                button,
                pressed,
                modifiers,
            },
            modifiers,
        );
        self.harness.run_steps(1);
    }

    fn click_at(&mut self, at: Pos2) {
        self.click_with(at, PointerButton::Primary, Modifiers::NONE);
    }

    fn click_with(&mut self, at: Pos2, button: PointerButton, modifiers: Modifiers) {
        self.button(at, button, true, modifiers);
        self.button(at, button, false, modifiers);
        self.harness.run_steps(3);
    }

    /// La molette. Vers le bas si c'est négatif.
    fn scroll(&mut self, at: Pos2, points: f32) {
        self.turn(at, points);
        self.harness.run_steps(10);
    }

    /// Un cran de la molette, sans attendre la fin du défilement.
    fn turn(&mut self, at: Pos2, points: f32) {
        self.harness.hover_at(at);
        self.harness.event(Input::MouseWheel {
            unit: MouseWheelUnit::Point,
            delta: vec2(0.0, points),
            phase: TouchPhase::Move,
            source: MouseWheelSource::Wheel,
            modifiers: Modifiers::NONE,
        });
    }

    fn drag(&mut self, from: Pos2, to: Pos2) {
        self.button(from, PointerButton::Primary, true, Modifiers::NONE);
        self.harness.hover_at(to);
        self.harness.run_steps(2);
        self.button(to, PointerButton::Primary, false, Modifiers::NONE);
        self.harness.run_steps(3);
    }

    /// Grisé, il ne répond pas.
    fn is_grey(&self, name: &str) -> bool {
        let button = self.harness.get_by_label(name);
        button.accesskit_node().is_disabled()
    }

    fn click(&mut self, name: &str) {
        self.harness.get_by_label(name).click();
        self.harness.run_steps(4);
    }

    /// Le dernier texte copié pendant ces images.
    fn copied_by(&mut self, event: Input) -> Option<String> {
        self.harness.event(event);
        self.harness.step();
        let commands = &self.harness.output().platform_output.commands;
        let copied = commands.iter().find_map(|command| match command {
            OutputCommand::CopyText(text) => Some(text.clone()),
            _ => None,
        });
        self.harness.run_steps(3);
        copied
    }

    /// Vrai si l'appli vient de demander le contenu du presse-papiers.
    fn asks_paste(&self) -> bool {
        let output = &self.harness.output().viewport_output[&ViewportId::ROOT];
        output.commands.contains(&ViewportCommand::RequestPaste)
    }
}

fn bold() -> Formatting {
    Formatting::Bold
}

// Usage 1 : ouvrir l'outil et écrire, sans rien cliquer.
#[test]
fn the_note_is_ready_to_write() {
    let mut bench = Bench::new("");
    bench.type_text("Bonjour ");
    bench.type_text("é");
    bench.press(Modifiers::NONE, Key::Enter);
    bench.type_text("**gras**");
    assert_eq!(bench.text(), "Bonjour é\ngras");
    assert_eq!(bench.formatted(bold()), ["gras"]);
    bench.harness.get_by_label("13 caractères");
}

// RG-323, RG-324 : de la première à la dernière ligne, dans les deux sens, puis copié.
#[test]
fn the_mouse_selects_from_one_line_to_another() {
    let mut bench = Bench::new("un deux\ntrois\n\nquatre cinq");
    let (top, bottom) = (bench.row(0, 0.0), bench.row(3, 700.0));
    bench.drag(top, bottom);
    assert_eq!(bench.selected(), "un deux\ntrois\n\nquatre cinq");
    let copied = bench.copied_by(Input::Copy);
    assert_eq!(copied.as_deref(), Some("un deux\ntrois\n\nquatre cinq"));
    let (end, start) = (bench.row(1, 700.0), bench.row(0, 700.0));
    bench.drag(end, start);
    assert_eq!(bench.selected(), "\ntrois");
    // Remplacée par la frappe.
    bench.type_text("X");
    assert_eq!(bench.text(), "un deuxX\n\nquatre cinq");
}

// RG-324
#[test]
fn clicks_select_a_word_then_a_line() {
    let mut bench = Bench::new("un deux trois\nquatre");
    let word = bench.row(0, 35.0);
    bench.click_at(word);
    assert_eq!(bench.selected(), "");
    bench.click_at(word);
    assert_eq!(bench.selected(), "deux");
    bench.click_at(word);
    assert_eq!(bench.selected(), "un deux trois");
    bench.press(CTRL, Key::A);
    assert_eq!(bench.selected(), "un deux trois\nquatre");
    // `Maj` + clic étend depuis le curseur.
    bench.harness.run_steps(20);
    let start = bench.row(0, 0.0);
    bench.click_at(start);
    let end = bench.row(1, 700.0);
    bench.click_with(end, PointerButton::Primary, Modifiers::SHIFT);
    assert_eq!(bench.selected(), "un deux trois\nquatre");
}

// RG-324 : une sélection va plus loin que ce qui est affiché.
#[test]
fn dragging_below_the_editor_scrolls() {
    let mut bench = Bench::new(&"ligne\n".repeat(200));
    let from = bench.row(0, 0.0);
    bench.button(from, PointerButton::Primary, true, Modifiers::NONE);
    let below = bench.editor().center_bottom() + vec2(0.0, 60.0);
    bench.harness.hover_at(below);
    bench.harness.run_steps(400);
    bench.button(below, PointerButton::Primary, false, Modifiers::NONE);
    assert_eq!(bench.selected().lines().count(), 200);
}

/// Va tout en bas, puis `Maj` + clic : toute la note est sélectionnée, comme avec un long log.
fn select_a_long_note() -> Bench {
    let mut bench = Bench::new(&"une ligne de texte\n".repeat(3000));
    let start = bench.row(0, 0.0);
    bench.click_at(start);
    let bar = bench.editor().right_bottom() + vec2(6.0, -4.0);
    bench.click_at(bar);
    assert!(bench.note().editor.top_line() > 2900);
    let end = bench.editor().right_bottom() - vec2(20.0, 20.0);
    bench.click_with(end, PointerButton::Primary, Modifiers::SHIFT);
    assert_eq!(bench.selected().lines().count(), 3000);
    bench
}

// La vue est en bas quand la note raccourcit d'un coup : elle ne doit pas chercher une ligne disparue.
#[test]
fn a_long_selection_can_be_replaced_from_the_end() {
    let mut bench = select_a_long_note();
    bench.type_text("X");
    // La dernière ligne, vide, n'était pas sélectionnée.
    assert_eq!(bench.text(), "X\n");
    bench.press(CTRL, Key::Z);
    assert_eq!(bench.selected().lines().count(), 3000);
}

#[test]
fn a_long_selection_can_be_cut_from_the_menu() {
    let mut bench = select_a_long_note();
    let place = bench.editor().center();
    bench.click_with(place, PointerButton::Secondary, Modifiers::NONE);
    bench.click("Couper");
    assert_eq!(bench.text(), "\n");
}

#[test]
fn a_long_paste_can_be_undone_from_the_end() {
    let mut bench = Bench::new("");
    bench.paste(&"une ligne de texte\n".repeat(3000));
    bench.press(CTRL, Key::Z);
    assert_eq!(bench.text(), "");
    bench.paste(&"mot ".repeat(20_000));
    bench.press(CTRL, Key::Z);
    assert_eq!(bench.text(), "");
}

// N'importe quelle suite d'actions, dans une note tantôt longue, tantôt vide : rien ne plante.
#[test]
fn any_sequence_of_actions_is_safe() {
    let mut random = Random::new();
    let mut bench = Bench::new("");
    let long = ["une ligne\n".repeat(80), "mot ".repeat(500)];
    let keys = [
        Key::Home,
        Key::End,
        Key::ArrowUp,
        Key::ArrowDown,
        Key::PageUp,
        Key::PageDown,
        Key::Backspace,
        Key::Delete,
        Key::Enter,
        Key::Tab,
    ];
    let buttons = [
        "Gras",
        "Aujourd'hui",
        "Accordéon",
        "Tâche",
        "Puce",
        "Bloc de code",
    ];
    for _ in 0..200 {
        let area = bench.editor();
        let (x, y) = (random.below(100) as f32, random.below(100) as f32);
        // Barre de défilement comprise.
        let place = area.min + (area.size() + vec2(10.0, 0.0)) * vec2(x, y) / 100.0;
        let modifiers = random.pick(&[Modifiers::NONE, Modifiers::SHIFT, CTRL]);
        match random.below(10) {
            0 => bench.paste(&long[random.below(2)]),
            1 | 2 => bench.press(CTRL, random.pick(&[Key::Z, Key::Y, Key::A])),
            3 => bench.type_text(&random.text()),
            4 | 5 => bench.click_with(place, PointerButton::Primary, modifiers),
            6 => bench.scroll(place, 900.0 - 20.0 * y),
            7 => bench.click(random.pick(&buttons)),
            _ => bench.press(modifiers, random.pick(&keys)),
        }
        let note = bench.note();
        assert!(note.editor.top_line() < note.editing.text().lines().len());
        assert_levels(note.editing.text().lines());
    }
}

// La page entière tient dans la fenêtre : la molette sur la barre de mise en forme ne la déplace pas.
#[test]
fn the_formatting_bar_never_scrolls() {
    let mut bench = Bench::new(&"ligne\n".repeat(100));
    let place = |bench: &Bench| bench.harness.get_by_label("Gras").rect();
    let before = place(&bench);
    bench.scroll(before.center(), -200.0);
    assert_eq!(place(&bench), before);
    assert_eq!(bench.note().editor.top_line(), 0);
    let text = bench.editor().center();
    bench.scroll(text, -200.0);
    assert_eq!(place(&bench), before);
    assert!(bench.note().editor.top_line() > 0);
}

// Les flèches gardent la colonne, et `Maj` étend la sélection.
#[test]
fn the_keyboard_moves_in_the_note() {
    let mut bench = Bench::new("première ligne\nab\ntroisième ligne");
    bench.press(Modifiers::NONE, Key::End);
    let end = bench.note().editing.selection().cursor;
    assert_eq!(end, Place::new(0, "première ligne".len()));
    bench.press(Modifiers::NONE, Key::ArrowDown);
    assert_eq!(bench.note().editing.selection().cursor, Place::new(1, 2));
    bench.press(Modifiers::NONE, Key::ArrowDown);
    let place = bench.note().editing.selection().cursor;
    assert!(place.line == 2 && place.at > 8, "{place:?}");
    bench.press(Modifiers::SHIFT, Key::ArrowUp);
    bench.press(Modifiers::SHIFT, Key::Home);
    assert!(bench.selected().starts_with("ab\ntrois"));
    bench.press(CTRL, Key::End);
    let end = bench.note().editing.text().end();
    assert_eq!(bench.note().editing.selection().cursor, end);
    bench.press(Modifiers::NONE, Key::ArrowDown);
    assert_eq!(bench.note().editing.selection().cursor, end);
    bench.press(CTRL, Key::Backspace);
    assert_eq!(bench.text(), "première ligne\nab\ntroisième ");
    // `Tab` n'emmène pas le clavier ailleurs (ADR 0037).
    bench.press(Modifiers::NONE, Key::Tab);
    bench.type_text("mot");
    assert_eq!(bench.text(), "première ligne\nab\ntroisième mot");
}

// Une longue ligne occupe plusieurs lignes à l'écran : `Fin` s'arrête à chacune.
#[test]
fn a_wrapped_line_is_followed_row_by_row() {
    let mut bench = Bench::new(&"mot ".repeat(100));
    bench.press(Modifiers::NONE, Key::End);
    let first = bench.note().editing.selection().cursor.at;
    assert!((20..399).contains(&first), "{first}");
    bench.press(Modifiers::NONE, Key::Home);
    assert_eq!(bench.note().editing.selection().cursor.at, 0);
    bench.press(Modifiers::NONE, Key::ArrowDown);
    assert_eq!(bench.note().editing.selection().cursor.at, first);
}

// Le curseur reste visible, et la fin de la note ne remonte pas plus haut que le bas.
#[test]
fn the_view_follows_the_cursor_in_a_large_note() {
    let mut bench = Bench::new(&"une ligne de texte\n".repeat(5000));
    let shown = |bench: &Bench| {
        let editor = bench.harness.get_by_role(Role::MultilineTextInput);
        editor.value().unwrap_or_default().lines().count()
    };
    assert!((10..40).contains(&shown(&bench)));
    bench.press(CTRL, Key::End);
    bench.type_text("fin");
    assert!((10..40).contains(&shown(&bench)));
    let editor = bench.harness.get_by_role(Role::MultilineTextInput);
    assert!(editor.value().is_some_and(|text| text.ends_with("\nfin")));
    bench.press(Modifiers::NONE, Key::PageUp);
    let line = bench.note().editing.selection().cursor.line;
    assert!((4960..4995).contains(&line), "{line}");
    bench.press(CTRL, Key::Home);
    assert_eq!(bench.note().editor.top_line(), 0);
}

// RG-329, RG-330, RG-399, RG-400 : chaque bouton, sur une sélection puis pour la suite de la frappe.
#[test]
fn each_button_formats_the_selection_then_what_is_typed() {
    for (name, formatting) in [
        ("Gras", Formatting::Bold),
        ("Italique", Formatting::Italic),
        ("Souligné", Formatting::Underline),
        ("Barré", Formatting::Strike),
        ("Code dans le texte", Formatting::Code),
        ("Couleur : Rouge", Formatting::Color(Some(TextColor::Red))),
        (
            "Surlignage : Jaune",
            Formatting::Highlight(Some(Highlight::Yellow)),
        ),
    ] {
        let mut bench = Bench::new("un deux");
        bench.press(CTRL | Modifiers::SHIFT, Key::ArrowRight);
        bench.click(name);
        assert_eq!(bench.formatted(formatting), ["un "], "{name}");
        // RG-332 : le bouton montre l'endroit du curseur.
        let is_on = |bench: &Bench| {
            let button = bench.harness.get_by_label(name);
            button.accesskit_node().toggled() == Some(eframe::egui::accesskit::Toggled::True)
        };
        assert!(is_on(&bench), "{name}");
        // Un deuxième clic l'enlève, et le clavier est resté à la note.
        bench.click(name);
        assert!(bench.formatted(formatting).is_empty() && !is_on(&bench));
        bench.press(CTRL, Key::End);
        bench.click(name);
        bench.type_text("X");
        bench.click(name);
        bench.type_text("Y");
        assert_eq!(bench.formatted(formatting), ["X"], "{name}");
        assert_eq!(bench.text(), "un deuxXY");
    }
}

// RG-331, RG-387, RG-388 : la flèche choisit, le bouton refait ce choix, et l'enlève s'il y est déjà.
#[test]
fn a_button_repeats_the_last_choice() {
    let mut bench = Bench::new("un deux");
    bench.press(CTRL | Modifiers::SHIFT, Key::ArrowRight);
    bench.click("Choisir la couleur");
    bench.click("Bleu");
    let blue = Formatting::Color(Some(TextColor::Blue));
    assert_eq!(bench.formatted(blue), ["un "]);
    bench.press(CTRL, Key::A);
    bench.click("Couleur : Bleu");
    assert_eq!(bench.formatted(blue), ["un deux"]);
    bench.click("Couleur : Bleu");
    assert!(bench.formatted(blue).is_empty());

    bench.click("Choisir le surlignage");
    bench.click("Vert");
    bench.click("Choisir le surlignage");
    bench.click("Aucun");
    let green = Formatting::Highlight(Some(Highlight::Green));
    assert!(bench.formatted(green).is_empty());
    bench.harness.get_by_label("Surlignage : Vert");

    bench.click("Taille : Normal");
    bench.click("H1");
    let title = Formatting::Size(Size::H1);
    assert_eq!(bench.formatted(title), ["un deux"]);
    bench.harness.get_by_label("Taille : H1");

    // Retenu à la fermeture.
    let tool = bench.harness.state_mut();
    let saved = tool.changed_settings().expect("changed settings");
    assert_eq!(tool.changed_settings(), None);
    let mut other = NotepadTool::new(logger(&AppFolder::new(None)), None);
    assert_eq!(other.load_settings(&saved), Ok(()));
    assert_eq!(other.settings.last_color, TextColor::Blue);
    assert_eq!(other.settings.last_highlight, Highlight::Green);
}

// RG-517, RG-537, RG-691 : un titre dans chaque type de ligne, dont le gras n'est jamais écrit dans la note. « Normal » l'enlève.
#[test]
fn every_kind_of_line_can_be_a_title() {
    for (before, after) in [
        ("", "\n"),
        ("- [ ] ", "\n"),
        ("- ", "\n"),
        ("<details open><summary>", "</summary>\n</details>\n"),
    ] {
        let plain = format!("{before}mot{after}");
        let mut bench = Bench::of(&plain);
        bench.press(CTRL, Key::A);
        let mut current = "Normal";
        for (name, tag) in [("H3", "h3"), ("H5", "h5"), ("Petit", "small")] {
            bench.click(&format!("Taille : {current}"));
            bench.click(name);
            let expected = format!("{before}<s:{tag}>mot</s>{after}");
            assert_eq!(bench.body(), expected);
            current = name;
        }
        bench.click(&format!("Taille : {current}"));
        bench.click("Normal");
        assert_eq!(bench.body(), plain);
    }
}

// RG-392 : une zone d'au moins 28 pixels de haut et 24 de large, jusqu'à son bord.
#[test]
fn every_button_is_large_enough() {
    let mut bench = Bench::new("un deux");
    for name in [
        "Taille : Normal",
        "Gras",
        "Italique",
        "Souligné",
        "Barré",
        "Code dans le texte",
        "Couleur : Rouge",
        "Choisir la couleur",
        "Surlignage : Jaune",
        "Choisir le surlignage",
        "Aide",
        "Aujourd'hui",
        "Un autre jour",
        "Accordéon",
        "Tâche",
        "Puce",
        "Bloc de code",
        "0 à faire",
    ] {
        let rect = bench.harness.get_by_label(name).rect();
        // RG-588 : une flèche est plus étroite, dans le même bouton que son dernier choix.
        let least = if name.starts_with("Choisir") || name == "Un autre jour" {
            20.0
        } else {
            24.0
        };
        assert!(rect.height() >= 28.0 && rect.width() >= least, "{name}");
    }
    bench.press(CTRL, Key::A);
    let rect = bench.harness.get_by_label("Gras").rect();
    bench.click_at(rect.left_top() + vec2(1.0, 1.0));
    assert_eq!(bench.formatted(bold()), ["un deux"]);
}

// RG-392 : chaque bord d'un bouton agit. Au-dessus et en dessous, rien ne change, après les 5 pixels
// de tolérance d'egui.
#[test]
fn a_bar_button_acts_up_to_its_edge_only() {
    for name in [
        "Gras",
        "Italique",
        "Souligné",
        "Barré",
        "Code dans le texte",
        "Couleur : Rouge",
        "Surlignage : Jaune",
        "Aujourd'hui",
        "Accordéon",
        "Tâche",
        "Puce",
        "Bloc de code",
    ] {
        let mut bench = Bench::of("mot\n");
        let rect = bench.rect(name);
        for (place, is_inside) in [
            (rect.left_top() + vec2(1.0, 1.0), true),
            (rect.right_bottom() - vec2(1.0, 1.0), true),
            // En dernier : à côté, un clic peut ouvrir autre chose.
            (rect.center_top() - vec2(0.0, 6.0), false),
            (rect.center_bottom() + vec2(0.0, 6.0), false),
        ] {
            bench.write_again("mot\n");
            bench.press(CTRL, Key::A);
            bench.click_at(place);
            assert_eq!(bench.body() != "mot\n", is_inside, "{name} {place:?}");
        }
    }
    // Ceux qui ouvrent quelque chose, et ce qui apparaît.
    for (name, opened) in [
        ("Taille : Normal", "Petit"),
        ("Choisir la couleur", "Orange"),
        ("Choisir le surlignage", "Jaune"),
        ("Un autre jour", "Choisir une date…"),
        ("Aide", "**texte**"),
        ("0 à faire", "Aucune tâche à faire dans cette note."),
    ] {
        let mut bench = Bench::of("mot\n");
        let rect = bench.rect(name);
        for (place, is_inside) in [
            (rect.left_top() + vec2(1.0, 1.0), true),
            (rect.right_bottom() - vec2(1.0, 1.0), true),
            (rect.center_top() - vec2(0.0, 6.0), false),
            (rect.center_bottom() + vec2(0.0, 6.0), false),
        ] {
            bench.write_again("mot\n");
            bench.click_at(place);
            assert_eq!(bench.has(opened), is_inside, "{name} {place:?}");
        }
    }
}

// RG-325 : au clavier.
#[test]
fn the_usual_shortcuts_undo_and_redo() {
    let mut bench = Bench::new("");
    bench.type_text("un");
    bench.press(CTRL, Key::A);
    bench.click("Gras");
    bench.press(CTRL, Key::Z);
    assert!(bench.formatted(bold()).is_empty());
    bench.press(CTRL, Key::Y);
    assert_eq!(bench.formatted(bold()), ["un"]);
    bench.press(CTRL, Key::Z);
    bench.press(CTRL, Key::Z);
    assert_eq!(bench.text(), "");
    bench.press(CTRL | Modifiers::SHIFT, Key::Z);
    assert_eq!(bench.text(), "un");
}

// RG-393 : au clavier puis au clic droit. Le collage suivant retrouve la mise en forme.
#[test]
fn a_formatted_copy_can_be_pasted_plain() {
    let mut bench = Bench::new("");
    bench.type_text("**mot**");
    bench.press(CTRL, Key::A);
    assert_eq!(bench.copied_by(Input::Cut).as_deref(), Some("mot"));
    assert_eq!(bench.text(), "");

    bench.harness.event(Input::Key {
        key: Key::V,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: CTRL | Modifiers::SHIFT,
    });
    bench.harness.step();
    assert!(bench.asks_paste());
    bench.paste("mot");
    assert_eq!(bench.text(), "mot");
    assert!(bench.formatted(bold()).is_empty());
    bench.paste("mot");
    assert_eq!(bench.formatted(bold()), ["mot"]);

    let place = bench.row(0, 5.0);
    bench.press(CTRL, Key::A);
    bench.click_with(place, PointerButton::Secondary, Modifiers::NONE);
    assert_eq!(bench.selected(), "motmot");
    bench.harness.get_by_label("Coller en texte brut").click();
    bench.harness.step();
    bench.harness.step();
    bench.paste("mot");
    assert_eq!(bench.text(), "mot");
    assert!(bench.formatted(bold()).is_empty());
}

#[test]
fn the_right_click_menu_works_on_the_selection() {
    let mut bench = Bench::new("un deux");
    let place = bench.row(0, 35.0);
    bench.click_with(place, PointerButton::Secondary, Modifiers::NONE);
    bench.click("Tout sélectionner");
    bench.click_with(place, PointerButton::Secondary, Modifiers::NONE);
    bench.click("Couper");
    assert_eq!(bench.text(), "");
    // Le clavier est revenu à la note.
    bench.type_text("suite");
    assert_eq!(bench.text(), "suite");
}

// RG-401 : la bulle montre chaque syntaxe. Un clic ailleurs la ferme.
#[test]
fn the_help_shows_every_syntax() {
    let mut bench = Bench::new("");
    let first = "**texte**";
    assert!(bench.harness.query_by_label(first).is_none());
    bench.click("Aide");
    for (mark, _) in markdown::MARKS {
        let typed = format!("{mark}texte{mark}");
        let mut found = bench.harness.get_all_by_label(&typed);
        assert!(found.next().is_some(), "{mark}");
    }
    for (mark, _) in markdown::LINE_STARTS {
        bench.harness.get_by_label(&format!("{mark}texte"));
    }
    for (mark, _) in &markdown::LINE_KINDS {
        let typed = [format!("{mark}texte"), (*mark).to_owned()];
        assert!(typed.iter().any(|typed| bench.has(typed)), "{mark}");
    }
    for name in ["Souligné", "Barré", "Taille : H1", "Taille : H6"] {
        assert!(bench.harness.query_all_by_label(name).next().is_some());
    }
    // Dans la plus petite fenêtre, la fin s'atteint avec la molette.
    let last = Texts::of(Language::French).undo_help.clone();
    let place = bench.rect("# texte").center();
    bench.scroll(place, -2000.0);
    assert!(window().contains_rect(bench.rect(&last)));
    // La bulle couvre la note : à gauche, il n'y a que la liste.
    bench.click_at(window().left_bottom() + vec2(10.0, -10.0));
    assert!(bench.harness.query_by_label(first).is_none());
}

/// La plus petite fenêtre.
fn window() -> Rect {
    Rect::from_min_size(Pos2::ZERO, vec2(852.0, 508.0))
}

// RG-413 : tous les gestes, dans les deux langues, entiers dans la largeur. Les derniers s'atteignent avec
// la molette.
#[test]
fn the_help_shows_what_cannot_be_guessed() {
    for (language, help, page) in [
        (Language::French, "Aide", "Clavier et souris"),
        (Language::English, "Help", "Keyboard and mouse"),
    ] {
        let folder = AppFolder::new(None);
        let mut bench = Bench::with(&folder, language, Arc::new(|| {}));
        let texts = Texts::of(language);
        bench.click(&texts.new_note_help);
        bench.click(help);
        bench.click(page);
        let gestures = texts.gestures(&NotepadSettings::default());
        let effects = gestures.iter().map(|(_, effect)| *effect);
        for text in effects.chain(texts.gesture_notes.iter().map(String::as_str)) {
            let place = bench.rect(text);
            let is_inside = place.left() >= 0.0 && place.right() <= window().right();
            assert!(is_inside, "{text} {place:?}");
        }
        assert!(window().contains_rect(bench.rect(gestures[0].1)));
        // Chaque phrase est en face de son geste, sans couvrir la suivante.
        let mut end = 0.0;
        for (gesture, effect) in &gestures {
            let (left, right) = (bench.rect(gesture), bench.rect(effect));
            let gap = (left.center().y - right.center().y).abs();
            assert!(
                gap < 2.0 && right.top() >= end,
                "{effect} {left:?} {right:?}"
            );
            end = right.bottom();
        }
        let place = bench.rect(gestures[0].1).center();
        bench.scroll(place, -2000.0);
        let last = texts.gesture_notes.last().expect("a note");
        assert!(window().contains_rect(bench.rect(last)));
        // Rouverte, elle montre la même page.
        bench.press(Modifiers::NONE, Key::Escape);
        assert!(!bench.has(page));
        bench.click(help);
        assert!(bench.has(gestures[0].1));
    }
}

// RG-435 : passer d'une page à l'autre, plusieurs fois, ne déplace pas la bulle.
#[test]
fn the_help_stays_in_place() {
    let mut bench = Bench::new("");
    bench.click("Aide");
    let pages = ["Mettre en forme pendant la saisie", "Clavier et souris"];
    let places = |bench: &Bench| pages.map(|page| bench.rect(page));
    let first = places(&bench);
    for page in [1, 0, 1, 0] {
        bench.click(pages[page]);
        bench.harness.run_steps(5);
        assert_eq!(places(&bench), first, "{}", pages[page]);
    }
    let button = bench.rect("Aide");
    assert!(window().contains_rect(first[0]) && first[0].top() > button.bottom());
    // Collée à droite : une bulle centrée dépasserait du bouton.
    let popup = bench
        .harness
        .ctx
        .memory(|memory| memory.layer_id_at(first[0].center()));
    let popup = popup.and_then(|layer| {
        bench
            .harness
            .ctx
            .memory(|memory| memory.area_rect(layer.id))
    });
    let right = popup.expect("an open help").right();
    assert!((right - button.right()).abs() < 1.0, "{right} {button:?}");
}

// Une ligne de 1 Mo sans retour à la ligne reste modifiable, au début comme à la fin.
#[test]
fn a_huge_single_line_stays_editable() {
    let mut bench = Bench::new(&"{\"cle\":1},".repeat(100_000));
    bench.type_text("A");
    bench.press(CTRL, Key::End);
    bench.type_text("Z");
    bench.press(Modifiers::NONE, Key::ArrowUp);
    bench.type_text("M");
    let text = bench.text();
    assert_eq!(text.len(), 1_000_003);
    assert!(text.starts_with("A{") && text.ends_with(",Z"));
    let place = text.find('M').expect("typed in the last rows");
    assert!(place > 999_000, "{place}");
}

// Les emojis de Windows arrivent comme une saisie composée.
#[test]
fn composed_input_is_accepted() {
    let mut bench = Bench::new("");
    bench.event(Input::Ime(eframe::egui::ImeEvent::Commit("😀".to_owned())));
    bench.type_text("ê");
    assert_eq!(bench.text(), "😀ê");
    assert!(bench.harness.output().platform_output.ime.is_some());
    bench.press(Modifiers::NONE, Key::Backspace);
    bench.press(Modifiers::NONE, Key::Backspace);
    assert_eq!(bench.text(), "");
}

#[test]
fn the_tool_speaks_english_too() {
    let folder = AppFolder::new(None);
    let mut bench = Bench::with(&folder, Language::English, Arc::new(|| {}));
    bench.click("New note");
    for name in ["Bold", "Underline", "Inline code", "Help"] {
        bench.harness.get_by_label(name);
    }
}

/// Un style vide ne cache pas un oubli dans `formatted`.
#[test]
fn a_plain_note_has_no_formatting() {
    let mut bench = Bench::new("un");
    let line = bench.note().editing.text().line(0).clone();
    assert!(line.runs().all(|(_, style)| style == Style::default()));
    let icon = bench.harness.state().icon();
    assert_eq!(icon, icons::NOTE_PENCIL);
}
