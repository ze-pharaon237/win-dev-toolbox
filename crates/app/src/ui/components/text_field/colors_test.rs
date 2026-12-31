use super::*;
use crate::core::random_test::Random;

/// Lit tout le texte, en autant de fois qu'il le faut.
fn read(lines: &mut ReadLines, text: &str) -> Pieces {
    lines.update(text);
    while lines.read("json") {}
    lines.join(&Visuals::dark(), None)
}

// RG-505, RG-506 : un JSON modifié n'importe où a les couleurs qu'il aurait eues lu en entier, et aucun
// caractère ne se perd.
#[test]
fn an_edited_text_has_the_same_colors_as_a_new_one() {
    let mut random = Random::new();
    let extra = [
        "{", "}", "[", "]", "\"", ":", ",", "\n", "\r\n", "12", "é", "/*", "\\", "true", "\n\n",
    ];
    let mut text = "{\n  \"a\": [1, 2],\n  \"b\": {\n    \"c\": \"d\"\n  }\n}".to_owned();
    let mut lines = ReadLines::default();
    for _ in 0..600 {
        let (from, to) = (random.place(&text), random.place(&text));
        let from = from.min(to);
        // Presque toujours une petite modification.
        let to = if random.below(20) == 0 {
            to.max(from)
        } else {
            from
        };
        text.replace_range(from..to, random.pick(&extra));
        let found = read(&mut lines, &text);
        assert_eq!(found, read(&mut ReadLines::default(), &text), "{text:?}");
        assert!(found.is_sorted_by_key(|(end, _)| *end));
        assert_eq!(found.last().map_or(0, |(end, _)| *end), text.len());
        let whole = job(
            &text,
            0..text.len(),
            &found,
            &FontId::monospace(12.0),
            Color::WHITE,
        );
        assert_eq!(whole.text, text);
    }
}

// RG-506 : une frappe ne relit que la ligne changée.
#[test]
fn typing_reads_only_the_changed_line() {
    let line = "  \"a\": 1,\n";
    let text = format!("{{\n{}}}", line.repeat(100));
    let mut lines = ReadLines::default();
    read(&mut lines, &text);
    let at = text.len() / 2;
    lines.update(&format!("{}2{}", &text[..at], &text[at..]));
    assert_eq!(lines.lines.len(), 102);
    let unread = lines.lines.iter().filter(|line| line.read.is_none());
    assert_eq!(unread.count(), 1);
}

// RG-506 : au-delà d'un Mo, aucune couleur, et rien n'est retenu.
#[test]
fn a_huge_text_has_no_colors() {
    let ctx = eframe::egui::Context::default();
    let mut lines = ReadLines::default();
    let output = ctx.run_ui(eframe::egui::RawInput::default(), |ui| {
        assert!(!lines.pieces(ui, Colors::Code("json"), "[1]").is_empty());
        let huge = "1\n".repeat(LONGEST_COLORED);
        assert!(lines.pieces(ui, Colors::Code("json"), &huge).is_empty());
    });
    output.drop_without_applying_deltas();
    assert!(lines.text.is_empty() && lines.lines.is_empty());
}

// RG-541 : une ligne choisie par l'outil a une seule couleur, sans rien changer au texte ni aux autres
// lignes.
#[test]
fn a_tool_can_color_whole_lines() {
    fn from_marker(_: &Visuals, line: &str, above: Option<Color>) -> Option<Color> {
        (line == "x" || above.is_some() && line == "1").then_some(Color::RED)
    }
    let visuals = Visuals::dark();
    let text = "1\nx\n1\n1\n[1]\n1";
    let mut lines = ReadLines::default();
    lines.update(text);
    while lines.read("json") {}
    let own = lines.join(&visuals, Some(from_marker));
    let red: Vec<_> = own
        .iter()
        .filter(|(_, color)| *color == Color::RED)
        .collect();
    assert_eq!(red, [&(8, Color::RED)]);
    assert_eq!(own[0], lines.join(&visuals, None)[0]);
    assert_eq!(own.last().map(|(end, _)| *end), Some(text.len()));
}
