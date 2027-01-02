//! Les cadres de la note : ceux des accordéons et des blocs de code, et celui de l'élément que je viens
//! de déplacer (RG-396).

use std::ops::Range;

use eframe::egui::{Painter, Rect, Stroke, StrokeKind, Visuals, pos2};

use super::{
    Frame,
    line_layout::LineLayout,
    line_room::{CARD_END, CARD_GAP, CODE_MARGIN, TITLE_MARGIN, across},
    scroll::Shown,
};
use crate::{
    tools::notepad::{
        domain::text::{line_kind::LineKind, note_text::NoteText, outline},
        themes,
    },
    ui::theme,
};

const RADIUS: u8 = 6;
/// Un cadre dont le bord n'est pas affiché dépasse de la zone.
const BEYOND: f32 = 20.0;
const MOVED_WIDTH: f32 = 2.0;

/// Un cadre à l'écran, et les lignes qu'il contient.
struct Card {
    lines: Range<usize>,
    rect: Rect,
    is_code: bool,
    /// Le nombre de cadres autour de lui.
    depth: usize,
}

pub fn paint(
    painter: &Painter,
    visuals: &Visuals,
    frame: &Frame<'_>,
    layout: &LineLayout,
    text: &NoteText,
    shown: &[Shown],
    moved: Option<usize>,
) {
    for card in cards(frame, layout, text, shown) {
        let (fill, edge) = if card.is_code {
            (themes::CODE_FILL, themes::CODE_EDGE)
        } else {
            // Le même fond au même niveau. Un accordéon dans un autre s'en distingue.
            let fills = [themes::ACCORDION_FILL, themes::ACCORDION_NESTED_FILL];
            (fills[card.depth % 2], themes::ACCORDION_EDGE)
        };
        let [fill, edge] = [fill, edge].map(|role| theme::tool_color(visuals, role));
        let edge = Stroke::new(1.0, edge);
        painter.rect(card.rect, RADIUS, fill, edge, StrokeKind::Inside);
    }
    if let Some(line) = moved {
        let lines = outline::element(text.lines(), line);
        if let Some(rect) = rect(frame, layout, shown, &lines) {
            let left = frame.text.left() + left_of(layout, text, line);
            let rect = rect
                .shrink2([0.0, CARD_GAP * frame.zoom / 2.0].into())
                .with_min_x(left);
            let edge = Stroke::new(MOVED_WIDTH, visuals.selection.bg_fill);
            painter.rect_stroke(rect, RADIUS, edge, StrokeKind::Outside);
        }
    }
}

/// Où commence une ligne, avec sa flèche, sa case ou sa puce.
pub fn left_of(layout: &LineLayout, text: &NoteText, line: usize) -> f32 {
    use super::line_room::{BULLET_MARGIN, QUOTE_MARGIN, TASK_MARGIN};

    let margin = match text.line(line).kind() {
        LineKind::Text => 0.0,
        LineKind::Accordion(_) => TITLE_MARGIN,
        LineKind::Task { .. } => TASK_MARGIN,
        LineKind::Bullet => BULLET_MARGIN,
        LineKind::Quote => QUOTE_MARGIN,
        LineKind::Code(_) => CODE_MARGIN,
    };
    let room = layout.room(line);
    room.left - room.numbers - margin * across(layout.zoom())
}

/// Ce que ces lignes occupent à l'écran, sur toute la largeur. Rien si aucune n'est affichée.
fn rect(
    frame: &Frame<'_>,
    layout: &LineLayout,
    shown: &[Shown],
    lines: &Range<usize>,
) -> Option<Rect> {
    let first = shown
        .iter()
        .position(|shown| shown.piece.line >= lines.start);
    let first = first.filter(|first| shown[*first].piece.line < lines.end)?;
    let piece = shown[first].piece;
    let is_start = (piece.line == lines.start && piece.slice == 0)
        || (layout.is_first_part(piece)
            && layout.scrolled_block(piece.line).as_ref() == Some(lines));
    let after = shown[first..]
        .iter()
        .find(|shown| shown.piece.line >= lines.end);
    let last = shown.last()?;
    let top = if is_start { shown[first].top } else { -BEYOND };
    let bottom = match after {
        Some(after) => after.top,
        // La note finit ici : rien de plus, un clic plus bas est sous la note (RG-383).
        None if layout.next(last.piece).is_none() => last.bottom,
        // Elle continue sous la zone.
        None => last.bottom + BEYOND,
    };
    let origin = frame.text.min;
    Some(Rect::from_min_max(
        pos2(frame.text.left(), origin.y + top),
        pos2(frame.text.right(), origin.y + bottom),
    ))
}

/// Les cadres affichés, chacun après celui qui le contient.
fn cards(frame: &Frame<'_>, layout: &LineLayout, text: &NoteText, shown: &[Shown]) -> Vec<Card> {
    let lines = text.lines();
    let Some(first) = shown.first().map(|shown| shown.piece.line) else {
        return Vec::new();
    };
    let mut starts: Vec<usize> = outline::ancestors(lines, first).collect();
    starts.reverse();
    if lines[first].kind().is_code() {
        starts.push(outline::block(lines, first).start);
    }
    for shown in shown {
        let line = match layout.scrolled_block(shown.piece.line) {
            Some(block) => block.start,
            None if shown.piece.slice == 0 => shown.piece.line,
            None => continue,
        };
        let is_card = matches!(lines[line].kind(), LineKind::Accordion(_))
            || outline::starts_block(lines, line);
        if is_card && !starts.contains(&line) {
            starts.push(line);
        }
    }
    let mut cards: Vec<Card> = Vec::new();
    for start in starts {
        let kind = lines[start].kind();
        if !kind.is_code() && !matches!(kind, LineKind::Accordion(_)) {
            continue;
        }
        let range = outline::element(lines, start);
        let Some(whole) = rect(frame, layout, shown, &range) else {
            continue;
        };
        // Plusieurs cadres peuvent finir sous la même ligne : le plus grand finit le plus bas.
        let around = cards.iter().filter(|card| card.lines.end == range.end);
        let gap = CARD_GAP * frame.zoom;
        let below = CARD_END * frame.zoom * around.count() as f32 + gap;
        let room = layout.room(start);
        let right = if kind.is_code() {
            room.right - CODE_MARGIN * frame.across
        } else {
            room.right - super::line_room::TITLE_RIGHT * frame.across
        };
        cards.push(Card {
            rect: Rect::from_min_max(
                pos2(
                    whole.left() + left_of(layout, text, start),
                    whole.top() + gap,
                ),
                pos2(whole.right() - right, whole.bottom() - below),
            ),
            depth: cards
                .iter()
                .filter(|card| card.lines.contains(&start))
                .count(),
            lines: range,
            is_code: kind.is_code(),
        });
    }
    cards
}
