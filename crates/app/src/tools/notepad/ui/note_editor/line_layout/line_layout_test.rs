use super::*;
use crate::tools::notepad::domain::{
    copied_text::CopiedText,
    editing::{Editing, Reach},
    random_test::Random,
    text::style::Formatting,
};

const WIDTH: f32 = 700.0;

fn editing(text: &str) -> Editing {
    Editing::new(CopiedText::default().paste(text, true))
}

fn layout_of(editing: &mut Editing) -> LineLayout {
    let mut layout = LineLayout::default();
    layout.set_looks(1.0, TitleLooks::default());
    layout.set_width(WIDTH, 1.0);
    let splices = editing.take_splices();
    layout.follow(editing.text(), &splices);
    layout
}

/// Les morceaux mis bout à bout redonnent la note, et chaque place retrouve son morceau.
fn assert_covers(layout: &LineLayout, editing: &Editing) {
    assert_eq!(layout.lines.len(), editing.text().lines().len());
    let mut piece = Some(Piece::default());
    let mut lines = vec![String::new(); layout.lines.len()];
    let mut previous = None;
    while let Some(current) = piece {
        assert_eq!(layout.previous(current), previous);
        let start = layout.place(current, 0);
        assert_eq!(layout.piece_at(start), (current, 0));
        lines[current.line] += layout.text(current);
        previous = piece;
        piece = layout.next(current);
    }
    let expected: Vec<_> = editing.text().lines().iter().map(|l| l.text()).collect();
    assert_eq!(lines, expected);
}

#[test]
fn only_a_very_long_line_is_cut() {
    let mut ordinary = editing(&"mot ".repeat(LONG_LINE / 4));
    assert_eq!(layout_of(&mut ordinary).lines[0].slices.len(), 0);

    for unit in ["mot ", "é", "{\"a\":1},", "😀"] {
        let mut long = editing(&unit.repeat(4 * LONG_LINE / unit.len()));
        let layout = layout_of(&mut long);
        assert_covers(&layout, &long);
        let slices = &layout.lines[0].slices;
        assert!(slices.len() > 10, "{unit}");
        assert!(slices.iter().all(|slice| slice.length <= 2 * SLICE));
    }
}

// Une frappe au milieu d'une ligne très longue ne refait que sa tranche.
#[test]
fn typing_in_a_long_line_keeps_the_other_slices() {
    let mut editing = editing(&"mot ".repeat(LONG_LINE));
    let mut layout = layout_of(&mut editing);
    for slice in &mut layout.lines[0].slices {
        // Une hauteur que seule une tranche gardée peut avoir.
        slice.height = 7.0;
    }
    editing.move_to(Place::new(0, 20_001), false);
    editing.type_text("é");
    let splices = editing.take_splices();
    layout.follow(editing.text(), &splices);
    let redone = layout.lines[0].slices.iter();
    assert_eq!(redone.filter(|slice| slice.height != 7.0).count(), 1);
    assert_covers(&layout, &editing);
}

// Quelles que soient les modifications, la mise en page suit la note.
#[test]
fn the_layout_follows_any_change() {
    let mut random = Random::new();
    let mut editing = editing(&format!("un\n{}\ntrois", "long, ".repeat(3000)));
    let mut layout = layout_of(&mut editing);
    for _ in 0..600 {
        // Parfois plusieurs modifications avant que l'affichage ne suive.
        for _ in 0..1 + random.below(3) {
            let place = |random: &mut Random, editing: &Editing| {
                let line = random.below(editing.text().lines().len());
                Place::new(line, random.place(editing.text().line(line).text()))
            };
            let start = place(&mut random, &editing);
            editing.move_to(start, false);
            match random.below(8) {
                0 => editing.start_line(),
                1 => editing.erase(Reach::PreviousLetter),
                2 => {
                    let end = place(&mut random, &editing);
                    editing.move_to(end, true);
                    editing.toggle(Formatting::Bold);
                }
                3 => editing.undo(),
                4 => editing.redo(),
                5 => {
                    let text = format!("{}\n{}", random.text(), random.text());
                    editing.paste(CopiedText::default().paste(&text, true));
                }
                _ => editing.type_text(&random.text()),
            }
        }
        let splices = editing.take_splices();
        layout.follow(editing.text(), &splices);
        assert_covers(&layout, &editing);
        let laid = layout.lines.iter().zip(editing.text().lines());
        assert!(
            laid.into_iter()
                .all(|(laid, line)| Arc::ptr_eq(&laid.line, line))
        );
    }
}

#[test]
fn a_height_gives_back_its_piece() {
    let mut editing = editing(&format!("un\n{}\ntrois", "long ".repeat(3000)));
    let mut layout = layout_of(&mut editing);
    let mut piece = Some(Piece::default());
    while let Some(current) = piece {
        let top = layout.top(current);
        assert_eq!(layout.at_height(top + 1.0).0, current);
        piece = layout.next(current);
    }
    let end = layout.total();
    assert_eq!(layout.at_height(end + 100.0).0.line, 2);
}

// RG-634 : une grande note vidée ne garde pas la place de ses anciennes lignes.
#[test]
fn an_emptied_note_gives_its_room_back() {
    let mut editing = editing(&"ligne\n".repeat(5000));
    let mut layout = layout_of(&mut editing);
    layout.total();
    editing.select_all();
    editing.erase(Reach::NextLetter);
    let splices = editing.take_splices();
    layout.follow(editing.text(), &splices);
    layout.total();
    assert_eq!(layout.lines.len(), 1);
    assert!(layout.lines.capacity() < 100 && layout.tops.capacity() < 100);
    assert!(editing.text().lines().capacity() < 100);
}

// RG-686 : une ligne jamais affichée a déjà la bonne taille, à peu près. Sinon, la barre de défilement saute.
#[test]
fn the_estimate_follows_the_zoom() {
    let text = "mot ".repeat(100);
    let mut editing = editing(&format!("{text}\n").repeat(50));
    let mut layout = layout_of(&mut editing);
    let plain = layout.total();
    layout.set_looks(2.0, TitleLooks::default());
    layout.set_width(WIDTH, 1.0);
    layout.follow(editing.text(), &[]);
    // Des lettres deux fois plus grandes : deux fois plus de rangées, deux fois plus hautes.
    let ratio = layout.total() / plain;
    assert!((3.5..4.5).contains(&ratio), "{ratio}");
}
