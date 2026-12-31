//! La couleur du code et le choix du langage (F-68, RG-342, RG-343, RG-425).

use eframe::egui::{Color32, Shape};

use super::{
    domain::{settings::ShortBlock, text::code_indent::CodeIndent},
    *,
};
use crate::core::code_colors::CodeLanguage;

const ALT: Modifiers = Modifiers::ALT;

impl Bench {
    /// La couleur de ce texte dans la note, s'il est dessiné d'un seul bloc.
    fn color_of(&self, text: &str) -> Option<Color32> {
        let shapes = &self.harness.output().shapes;
        shapes.iter().find_map(|shape| {
            let Shape::Text(shape) = &shape.shape else {
                return None;
            };
            let job = &shape.galley.job;
            let mut sections = job.sections.iter();
            let section = sections.find(|section| {
                job.text
                    .get(section.byte_range.start.0..section.byte_range.end.0)
                    == Some(text)
            });
            section.map(|section| section.format.color)
        })
    }

    /// Dans le menu ouvert, au clavier : il défile jusqu'à lui.
    fn pick_language(&mut self, wanted: CodeLanguage) {
        let mut all = CodeLanguage::ALL.iter();
        let at = all.position(|language| *language == wanted);
        for _ in 0..at.expect("in the menu") {
            self.press(Modifiers::NONE, Key::ArrowDown);
        }
        let name = Texts::of(Language::French).language_name(wanted);
        let place = self.rect(name);
        assert!(self.harness.ctx.content_rect().contains_rect(place));
        self.press(Modifiers::NONE, Key::Enter);
    }

    fn syntax(&self) -> &'static theme::Syntax {
        theme::syntax(&self.harness.ctx.global_style().visuals)
    }
}

// RG-343 : la couleur suit la frappe, même loin de ce que je tape. RG-379 : le code ne change pas.
#[test]
fn the_colors_follow_the_typing() {
    let body = "```java\nint a;\nreturn 12;\n```\n";
    let mut bench = Bench::of(body);
    let colors = bench.syntax();
    assert_eq!(bench.color_of("return"), Some(colors.keyword));
    assert_eq!(bench.color_of("12"), Some(colors.number));
    assert_eq!(bench.body(), body);
    bench.put_cursor(0, 0);
    // Un commentaire ouvert prend les lignes suivantes.
    bench.type_text("/*");
    assert_eq!(bench.color_of("return 12;"), Some(colors.comment));
    bench.type_text("*/");
    assert_eq!(bench.color_of("return"), Some(colors.keyword));
    bench.press(CTRL, Key::Z);
    assert_eq!(bench.body(), body);
}

// RG-378 : un langage inconnu est affiché tel quel, sans couleurs.
#[test]
fn an_unknown_language_has_no_colors() {
    let body = "```cobol 85\nreturn 12;\n```\n";
    let mut bench = Bench::of(body);
    assert!(bench.has(&format!("Langage du bloc : cobol 85 {}", icons::CARET_DOWN)));
    let text = bench.harness.ctx.global_style().visuals.text_color();
    assert_eq!(bench.color_of("return 12;"), Some(text));
    bench.put_cursor(0, 0);
    bench.type_text("x");
    assert_eq!(bench.body(), "```cobol 85\nxreturn 12;\n```\n");
}

// RG-343 : une ligne très longue, coupée en tranches, a les mêmes couleurs.
#[test]
fn a_very_long_line_has_colors() {
    let line = "{\"a\": 12}, ".repeat(1200);
    let mut bench = Bench::of(&format!("```json\n{line}\n```\n"));
    let colors = bench.syntax();
    assert_eq!(bench.color_of("\"a\""), Some(colors.key));
    bench.press(CTRL, Key::End);
    bench.harness.run_steps(3);
    assert_eq!(bench.color_of("\"a\""), Some(colors.key));
    assert_eq!(bench.color_of("12"), Some(colors.number));
}

// RG-347 : une ligne trop longue passe à la ligne, sans changer le texte.
#[test]
fn a_long_line_of_code_is_wrapped() {
    let line = "int a = 12; ".repeat(20);
    let body = format!("```java\n{line}\n```\n");
    let mut bench = Bench::of(&body);
    let shapes = &bench.harness.output().shapes;
    let rows = shapes.iter().find_map(|shape| match &shape.shape {
        Shape::Text(text) if text.galley.job.text == line => Some(text.galley.rows.len()),
        _ => None,
    });
    assert!(rows > Some(1), "{rows:?}");
    assert_eq!(bench.body(), body);
}

// RG-342, RG-425, RG-436 : dans l'en-tête, au clavier. Rien de ce que je tape n'arrive à la note (RG-389).
#[test]
fn the_language_is_chosen_in_the_header() {
    let mut bench = Bench::of("```\nint a;\n```\n");
    bench.click(&format!(
        "Langage du bloc : Texte brut {}",
        icons::CARET_DOWN
    ));
    assert!(bench.has("Batch"));
    bench.type_text("z");
    bench.pick_language(CodeLanguage::Java);
    assert_eq!(bench.body(), "```java\nint a;\n```\n");
    assert!(!bench.has("Batch"));
    let last = bench.harness.state().settings.last_language;
    assert_eq!(last, CodeLanguage::Java);
    // Le clavier est revenu à la note.
    bench.type_text("y");
    assert!(bench.body().contains('y'));
}

// Le choix encadré garde sa hauteur et son nom sur une ligne, du plus court au plus long.
#[test]
fn the_marked_language_does_not_move() {
    // Avec « C » coché, un nom long est le plus large du menu : il n'a aucune place en trop.
    let mut bench = Bench::of("```c\nint a;\n```\n");
    bench.click(&format!("Langage du bloc : C {}", icons::CARET_DOWN));
    bench.press(Modifiers::NONE, Key::Home);
    bench.harness.run_steps(10);
    let texts = Texts::of(Language::French);
    let height = bench.rect("Batch").height();
    let name_in = |text: &str| text.replace(icons::CHECK, "").trim_end().to_owned();
    for language in CodeLanguage::ALL {
        let name = texts.language_name(language);
        assert_eq!(bench.rect(name).height(), height, "{name}");
        let shapes = &bench.harness.output().shapes;
        let rows = shapes.iter().find_map(|shape| match &shape.shape {
            Shape::Text(text) if name_in(&text.galley.job.text) == name => {
                Some(text.galley.rows.len())
            }
            _ => None,
        });
        assert_eq!(rows, Some(1), "{name}");
        bench.press(Modifiers::NONE, Key::ArrowDown);
        // Le temps que le menu défile.
        bench.harness.run_steps(10);
    }
}

// RG-449 : une lettre va d'un langage à l'autre, visible, et rien n'arrive à la note.
#[test]
fn a_letter_finds_a_language() {
    let mut bench = Bench::of("```\nint a;\n```\n");
    let button = format!("Langage du bloc : Texte brut {}", icons::CARET_DOWN);
    bench.click(&button);
    for name in ["Java", "JavaScript", "JSON", "Java", "JavaScript", "JSON"] {
        bench.type_text("j");
        bench.press(Modifiers::NONE, Key::J);
        bench.harness.run_steps(10);
        assert!(window().contains_rect(bench.rect(name)), "{name}");
    }
    // Aucun langage ne commence par Z : le choix encadré ne bouge pas.
    bench.press(Modifiers::NONE, Key::Z);
    bench.press(Modifiers::NONE, Key::Enter);
    assert_eq!(bench.body(), "```json\nint a;\n```\n");
}

// RG-387, RG-388, RG-425 : la flèche de la barre, puis le bouton refait ce choix.
#[test]
fn the_button_uses_the_last_language() {
    let mut bench = Bench::of("mot\n");
    bench.press(CTRL, Key::A);
    bench.shortcut(ALT | Modifiers::SHIFT, 'E');
    bench.pick_language(CodeLanguage::Json);
    assert_eq!(bench.body(), "```json\nmot\n```\n");
    bench.shortcut(ALT, 'E');
    assert_eq!(bench.body(), "mot\n");
    bench.shortcut(ALT, 'E');
    assert!(
        bench.body().starts_with("mot\n```json\n"),
        "{}",
        bench.body()
    );
    // RG-425 : trois accents graves font toujours un texte brut.
    let mut bench = Bench::of("\n");
    bench.harness.state_mut().settings.last_language = CodeLanguage::Json;
    bench.type_text("```");
    assert_eq!(bench.body(), "```\n\n```\n");
}

// RG-342, RG-345 : dans un bloc agrandi aussi. `Échap` ferme d'abord le menu.
#[test]
fn the_language_is_chosen_in_an_enlarged_block() {
    let mut bench = Bench::of("```\nint a;\n```\n");
    bench.click("Agrandir");
    let button = format!("Texte brut {}", icons::CARET_DOWN);
    bench.click(&button);
    bench.press(Modifiers::NONE, Key::Escape);
    assert!(!bench.has("Batch") && bench.has(&button));
    bench.click(&button);
    bench.pick_language(CodeLanguage::JavaScript);
    bench.press(Modifiers::NONE, Key::Escape);
    assert_eq!(bench.body(), "```javascript\nint a;\n```\n");
}

// RG-433 : un long code collé se referme dès que je clique ailleurs. RG-434 : à la longueur choisie.
#[test]
fn a_long_pasted_block_is_cut() {
    let mut bench = Bench::of("debut\n```\n\n```\n");
    bench.harness.state_mut().settings.short_block = ShortBlock::Ten;
    bench.put_cursor(1, 0);
    let code: Vec<String> = (1..=40).map(|line| format!("ligne {line}")).collect();
    bench.paste(&code.join("\n"));
    assert!(bench.shown().contains(&"ligne 40".to_owned()));
    bench.press(CTRL, Key::Home);
    bench.harness.run_steps(3);
    assert!(bench.has("Afficher les 40 lignes"));
    assert!(bench.shown().contains(&"ligne 10".to_owned()));
    assert!(!bench.shown().contains(&"ligne 11".to_owned()));
    // Changé dans les réglages, sans rien toucher à la note.
    bench.harness.state_mut().settings.short_block = ShortBlock::All;
    bench.harness.run_steps(3);
    assert!(bench.shown().contains(&"ligne 11".to_owned()) && !bench.has("Afficher les 40 lignes"));
    // `Ctrl` + `Z` ne connaît que le collage.
    bench.press(CTRL, Key::Z);
    assert_eq!(bench.body(), "debut\n```\n\n```\n");
}

// RG-441, RG-388 : la taille choisie dans l'en-tête sert à `Tab`, et aux blocs suivants.
#[test]
fn the_tab_size_is_chosen_in_the_header() {
    let mut bench = Bench::of("```java\nint a;\n```\n");
    bench.click(&format!("Tab : 4 {}", icons::CARET_DOWN));
    bench.click("2 espaces");
    assert_eq!(bench.body(), "```java tab=2\nint a;\n```\n");
    bench.put_cursor(0, 0);
    bench.press(Modifiers::NONE, Key::Tab);
    bench.press(Modifiers::NONE, Key::Tab);
    bench.press(Modifiers::NONE, Key::Backspace);
    assert_eq!(bench.body(), "```java tab=2\n  int a;\n```\n");
    let last = bench.harness.state().settings.last_indent;
    assert_eq!(last, CodeIndent::Two);
}

// RG-442 : seulement pour du JSON. Une erreur donne sa ligne, et ne change rien.
#[test]
fn a_json_block_has_a_format_button() {
    let mut bench = Bench::of("```json\n[1]\n```\n");
    bench.click("Formater");
    assert_eq!(bench.body(), "```json\n[\n    1\n]\n```\n");
    let mut bench = Bench::of("```json\n[1,]\n```\n");
    bench.click("Formater");
    assert_eq!(bench.body(), "```json\n[1,]\n```\n");
    assert!(bench.has("JSON incorrect à la ligne 1 : aucune modification"));
    assert!(bench.has(icons::X_CIRCLE) && !bench.has(icons::CHECK));
    assert!(!Bench::of("```java\n[1]\n```\n").has("Formater"));
}

// RG-440 : du Markdown collé. Dans un bloc de code, il reste tel quel.
#[test]
fn markdown_is_formatted_when_pasted() {
    let mut bench = Bench::of("\n");
    bench.paste("## Un\n\n- __deux__");
    assert_eq!(bench.body(), "<s:h2>Un</s>\n\n- **deux**\n");
    bench.press(CTRL, Key::Z);
    assert_eq!(bench.text(), "## Un\n\n- __deux__");
    let mut bench = Bench::of("```\n\n```\n");
    bench.put_cursor(0, 0);
    bench.paste("- __deux__");
    assert_eq!(bench.body(), "```\n- __deux__\n```\n");
    let mut bench = Bench::of("\n");
    bench.harness.state_mut().settings.converts_markdown = false;
    bench.paste("- __deux__");
    assert_eq!(bench.text(), "- __deux__");
}
