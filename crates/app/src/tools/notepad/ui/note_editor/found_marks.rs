//! Le fond des résultats de la recherche (RG-426). Celui où je suis est aussi sélectionné.

use std::ops::Range;

use eframe::egui::{Galley, Painter, Rect, Visuals};

use super::{Frame, NoteEditor, scroll::Shown};
use crate::tools::notepad::{
    domain::{search::Found, text::style::Highlight},
    ui::formatted_text,
};

const RADIUS: f32 = 2.0;

impl NoteEditor {
    /// `found` est dans l'ordre de la note. Il peut dater d'avant la dernière frappe.
    pub(super) fn paint_found(
        &self,
        painter: &Painter,
        visuals: &Visuals,
        frame: &Frame<'_>,
        shown: &[Shown],
        found: &[Found],
    ) {
        let color = formatted_text::highlight(visuals, Highlight::Yellow);
        for piece in shown {
            let clip = piece.clip(painter.clip_rect(), frame.text.top());
            let painter = painter.with_clip_rect(clip);
            let text = self.layout.text(piece.piece);
            let first = self.layout.place(piece.piece, 0);
            let from = found.partition_point(|found| found.end() <= first);
            for found in &found[from..] {
                let start = found.start.saturating_sub(first.at);
                if found.line != first.line || start >= text.len() {
                    break;
                }
                let end = (found.end - first.at).min(text.len());
                let (Some(before), Some(inside)) = (text.get(..start), text.get(start..end)) else {
                    continue;
                };
                let start = before.chars().count();
                let letters = start..start + inside.chars().count();
                for rect in rects(&piece.galley, letters) {
                    let rect = rect.translate(frame.text.min.to_vec2() + piece.text);
                    painter.rect_filled(rect, RADIUS, color);
                }
            }
        }
    }
}

/// La place de ces caractères, une par rangée de l'écran.
fn rects(galley: &Galley, letters: Range<usize>) -> Vec<Rect> {
    let mut rects = Vec::new();
    let mut first = 0;
    for row in &galley.rows {
        let last = first + row.glyphs.len();
        let (start, end) = (letters.start.max(first), letters.end.min(last));
        if start < end {
            let glyphs = &row.glyphs[start - first..end - first];
            let rect = glyphs.iter().map(|glyph| glyph.logical_rect());
            let rect = rect.reduce(Rect::union).unwrap_or(Rect::NOTHING);
            rects.push(rect.translate(row.pos.to_vec2()));
        }
        first = last;
    }
    rects
}
