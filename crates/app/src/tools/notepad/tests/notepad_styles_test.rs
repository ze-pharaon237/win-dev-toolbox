//! L'aspect des titres (F-94), et le style des nouveaux accordéons et des nouvelles citations (F-92).

use super::*;
use crate::ui::style;

impl Bench {
    /// Vrai si tout ce texte est peint en gras.
    fn is_painted_bold(&self, text: &str) -> bool {
        let mut found = None;
        self.harness.each_shape(|shape| {
            if let Shape::Text(shape) = shape
                && shape.galley.text() == text
            {
                let sections = &shape.galley.job.sections;
                let is_bold = |family| family == &style::bold();
                found = Some(sections.iter().all(|it| is_bold(&it.format.font_id.family)));
            }
        });
        found.expect("a painted text")
    }

    /// Le nombre de traits peints dans la note, sur presque toute sa largeur.
    fn bars(&self) -> usize {
        let (editor, mut count) = (self.editor(), 0);
        self.harness.each_shape(|shape| {
            if let Shape::LineSegment { points: [a, b], .. } = shape
                && editor.contains(*a)
                && a.y == b.y
                && b.x - a.x > editor.width() / 2.0
            {
                count += 1;
            }
        });
        count
    }
}

// RG-690, RG-691 : tous les titres de ce niveau changent, dans la note ouverte, sans la modifier.
#[test]
fn a_title_look_changes_the_open_note() {
    let body = "<s:h1>un</s>\n<s:h3>trois</s>\ntexte\n<s:h1>deux</s>\n";
    let mut bench = Bench::of(body);
    let revision = bench.note().editing.revision();
    assert_eq!(bench.bars(), 2);
    assert!(
        ["un", "trois", "deux"]
            .iter()
            .all(|it| bench.is_painted_bold(it))
    );
    assert!(!bench.is_painted_bold("texte"));
    bench.harness.state_mut().settings.titles.h1 = Default::default();
    bench.harness.state_mut().settings.titles.h3.bar = true;
    bench.harness.run_steps(3);
    assert_eq!(bench.bars(), 1);
    assert!(!bench.is_painted_bold("un") && !bench.is_painted_bold("deux"));
    assert!(bench.is_painted_bold("trois"));
    assert_eq!(bench.note().editing.revision(), revision);
    assert_eq!(bench.body(), body);
}

// RG-692 : une partie d'une ligne, ou une ligne d'un autre type, n'est pas un titre.
#[test]
fn only_a_whole_line_of_text_is_a_title() {
    for body in [
        "un <s:h1>deux</s>\n",
        "<details open><summary><s:h1>un</s></summary>\n</details>\n",
        "> <s:h1>un</s>\n",
        "- <s:h1>un</s>\n",
        "- [ ] <s:h1>un</s>\n",
    ] {
        let bench = Bench::of(body);
        assert_eq!(bench.bars(), 0, "{body}");
        let text = if body.contains("deux") {
            "un deux"
        } else {
            "un"
        };
        assert!(!bench.is_painted_bold(text), "{body}");
    }
}

// RG-690 : la barre apparaît et disparaît pendant la frappe, sans recouvrir la ligne suivante.
#[test]
fn a_bar_follows_the_typing() {
    let mut bench = Bench::of("un\nsuite\n");
    assert_eq!(bench.bars(), 0);
    bench.type_text("# ");
    assert_eq!(bench.bars(), 1);
    bench.press(CTRL, Key::Z);
    assert_eq!(bench.bars(), 0);
}

// RG-677, RG-690 : chaque case et chaque liste change sa ligne, et la suivante n'a pas besoin d'un redémarrage.
#[test]
fn the_styles_are_chosen_in_the_settings() {
    let bench = Bench::new("");
    let window = WindowBuilder::new().size(852.0, 1600.0);
    let tool = bench.harness.into_tool();
    let mut harness = window.build(tool, |ui, tool: &mut NotepadTool| {
        show_all_settings(ui, tool, Language::French);
    });
    let mut click = |role, name: &str| {
        harness.get_by_role_and_label(role, name).click();
        harness.run_steps(4);
    };
    // RG-746 : la colonne, puis la ligne.
    click(Role::CheckBox, "Souligné : Accordéon");
    click(Role::CheckBox, "Italique : Citation");
    click(Role::CheckBox, "Barré : Accordéon du jour");
    click(Role::CheckBox, "Gras : H1");
    click(Role::CheckBox, "Barre dessous : H6");
    click(Role::ComboBox, "Citation");
    click(Role::Button, "H4");
    let settings = &harness.state().settings;
    let styles = settings.default_styles;
    assert!(styles.accordion.underline && styles.quote.italic && styles.day.strike);
    assert!(!styles.accordion.italic && !styles.quote.underline);
    assert_eq!(
        (styles.quote.size, styles.accordion.size),
        (Size::H4, Size::Normal)
    );
    assert!(!settings.titles.h1.bold && settings.titles.h2.bold && settings.titles.h6.bar);
}

// RG-746 : le nom d'une colonne n'est écrit qu'une fois, au-dessus de ses cases, et un titre montre sa barre.
#[test]
fn the_styles_are_in_two_tables() {
    let bench = Bench::new("");
    let window = WindowBuilder::new().size(646.0, 1600.0);
    let mut harness = window.build(bench.harness.into_tool(), |ui, tool: &mut NotepadTool| {
        tool.show_settings(ui, 1, Language::French);
    });
    harness.run_steps(3);
    let rect = |role, name: &str| harness.get_by_role_and_label(role, name).rect();
    for (title, rows) in [
        ("Souligné", ["Accordéon", "Citation"]),
        ("Barre dessous", ["H1", "H6"]),
    ] {
        let title_place = rect(Role::Label, title);
        let sizes = rect(Role::ComboBox, "Citation").center().x;
        assert!((sizes - rect(Role::Label, "Taille").center().x).abs() < 1.5);
        for row in rows {
            let cell = rect(Role::CheckBox, &format!("{title} : {row}"));
            assert!((cell.center().x - title_place.center().x).abs() < 1.5);
            assert!(cell.top() > title_place.bottom());
        }
    }
    let bars = |harness: &ToolWindow<NotepadTool>, name: &str| {
        let text = harness.get_by_role_and_label(Role::Label, name).rect();
        let mut count = 0;
        harness.each_shape(|shape| {
            if let Shape::LineSegment { points: [a, b], .. } = shape
                && a.y == b.y
                && a.x == text.left()
                && (text.bottom()..text.bottom() + 6.0).contains(&a.y)
            {
                count += 1;
            }
        });
        count
    };
    assert_eq!((bars(&harness, "H1"), bars(&harness, "H6")), (1, 0));
    for name in ["Barre dessous : H1", "Barre dessous : H6"] {
        harness.get_by_label(name).click();
        harness.run_steps(3);
    }
    assert_eq!((bars(&harness, "H1"), bars(&harness, "H6")), (0, 1));
}

// F-92 : le réglage agit dans la note, avec « Aujourd'hui » aussi.
#[test]
fn a_new_accordion_takes_the_chosen_style() {
    let mut bench = Bench::of("\n");
    let styles = &mut bench.harness.state_mut().settings.default_styles;
    styles.accordion.underline = true;
    styles.day.bold = true;
    bench.harness.run_steps(2);
    bench.type_text(">> Courses");
    assert_eq!(bench.formatted(Formatting::Underline), ["Courses"]);
    bench.click("Aujourd'hui");
    assert_eq!(bench.formatted(bold()).len(), 1);
}
