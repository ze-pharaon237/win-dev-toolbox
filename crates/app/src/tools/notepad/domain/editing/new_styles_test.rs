//! Le style par défaut des nouveaux accordéons et des nouvelles citations (F-92).

use chrono::NaiveDate;

use super::*;
use crate::tools::notepad::domain::default_styles::{DefaultStyle, DefaultStyles};

const ACCORDION: DefaultStyle = DefaultStyle {
    size: Size::H2,
    bold: false,
    italic: false,
    underline: true,
    strike: false,
};
const QUOTE: DefaultStyle = DefaultStyle {
    size: Size::Normal,
    bold: false,
    italic: true,
    underline: false,
    strike: true,
};

fn styled(body: &str) -> Editing {
    let mut editing = Editing::new(lines(body));
    editing.set_default_styles(DefaultStyles {
        accordion: ACCORDION,
        quote: QUOTE,
        ..DefaultStyles::default()
    });
    editing
}

/// Une façon de créer une ligne.
type Create = fn(&mut Editing);

/// Chaque morceau d'une ligne, avec sa mise en forme.
fn runs(editing: &Editing, line: usize) -> Vec<(String, Style)> {
    let line = editing.text().line(line);
    let runs = line.runs();
    runs.map(|(range, style)| (line.text()[range].to_owned(), style))
        .collect()
}

fn run(text: &str, style: Style) -> (String, Style) {
    (text.to_owned(), style)
}

// RG-679 : le bouton, la marque, le type de ligne et `Entrée`.
#[test]
fn every_way_of_creating_takes_the_style() {
    let ways: [(DefaultStyle, Create); 5] = [
        (ACCORDION, |editing| editing.add_accordion()),
        (ACCORDION, |editing| editing.type_text(">> ")),
        (QUOTE, |editing| editing.type_text("> ")),
        (QUOTE, |editing| editing.toggle_kind(&LineKind::Quote)),
        (QUOTE, |editing| {
            editing.type_text("> a");
            editing.start_line();
        }),
    ];
    for (at, (default, create)) in ways.into_iter().enumerate() {
        let mut editing = styled("");
        create(&mut editing);
        assert_eq!(editing.style_here(), default.style(), "{at}");
        editing.type_text("mot");
        let line = editing.selection().cursor.line;
        assert_eq!(runs(&editing, line), [run("mot", default.style())], "{at}");
    }
    let mut editing = styled("");
    let day = NaiveDate::from_ymd_opt(2026, 12, 23).expect("a valid date");
    editing.open_day(day, day, "Mercredi");
    let style = DefaultStyles::default().day.style();
    assert_eq!(runs(&editing, 0), [run("Mercredi", style)]);
    // Le texte de l'accordéon n'est pas son titre.
    assert_eq!(editing.style_here(), Style::default());
}

// RG-679, RG-680 : une ligne déjà écrite garde sa mise en forme, et une seule annulation suffit.
#[test]
fn a_written_line_keeps_its_formatting() {
    for (create, default) in [(">> ", ACCORDION), ("> ", QUOTE)] {
        let mut editing = styled("<c:red>un</c> <s:h1>deux</s>\n");
        let before = runs(&editing, 0);
        editing.type_text(create);
        let expected: Vec<_> = before
            .iter()
            .map(|(text, style)| run(text, default.add_to(*style)))
            .collect();
        assert_eq!(runs(&editing, 0), expected);
        assert_eq!(expected[2].1.size, Size::H1);
        editing.undo();
        let typed = editing.text().line(0);
        assert_eq!(*typed.kind(), LineKind::Text);
        assert_eq!(typed.text(), format!("{create}un deux"));
    }
}

// RG-680 : sur un seul mot, puis sur toute la ligne.
#[test]
fn the_style_can_be_removed() {
    let mut editing = styled("");
    editing.type_text(">> un deux");
    select(&mut editing, (0, 3), (0, 7));
    editing.toggle(Formatting::Underline);
    let plain = Style {
        underline: false,
        ..ACCORDION.style()
    };
    let expected = [run("un ", ACCORDION.style()), run("deux", plain)];
    assert_eq!(runs(&editing, 0), expected);
    let again = Editing::new(lines(&written(editing.text().lines())));
    assert_eq!(runs(&again, 0), expected);
    editing.select_all();
    editing.put(Formatting::Size(Size::Normal));
    assert!(
        runs(&editing, 0)
            .iter()
            .all(|(_, style)| style.size == Size::Normal)
    );
}

// RG-681 : laissé vide, puis rempli plus tard, même après une réouverture.
#[test]
fn an_empty_title_keeps_the_style() {
    let mut editing = styled("mot\n");
    editing.move_to(Place::new(0, 3), false);
    editing.add_accordion();
    editing.move_to(Place::new(0, 0), false);
    let body = written(editing.text().lines());
    for mut editing in [editing, styled(&body)] {
        editing.move_to(Place::new(1, 0), false);
        editing.type_text("titre");
        assert_eq!(runs(&editing, 1), [run("titre", ACCORDION.style())]);
    }
}

// RG-682 : ni les lignes déjà là, ni ce que je colle.
#[test]
fn what_is_already_written_does_not_change() {
    let body = "<details open><summary>a</summary>\n> b\n</details>\n";
    let mut editing = styled(body);
    assert_eq!(written(editing.text().lines()), body);
    editing.type_text("c");
    assert_eq!(runs(&editing, 0), [run("ca", Style::default())]);
    let mut editing = styled("");
    editing.paste(CopiedText::default().paste("> un\n>> deux", true));
    for line in 0..2 {
        assert!(
            runs(&editing, line)
                .iter()
                .all(|(_, style)| *style == Style::default())
        );
    }
}

// RG-683 : un `.md` modifié sur place ne reçoit aucune marque.
#[test]
fn a_markdown_file_gets_no_style() {
    let mut editing = styled("");
    editing.keep_to_markdown();
    editing.type_text("> un");
    editing.start_line();
    editing.type_text("deux");
    for line in 0..2 {
        let kind = editing.text().line(line).kind();
        assert_eq!(*kind, LineKind::Quote);
        assert!(
            runs(&editing, line)
                .iter()
                .all(|(_, style)| *style == Style::default())
        );
    }
}
