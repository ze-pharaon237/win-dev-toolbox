//! Les lignes cachées par un accordéon replié (RG-337). Un long bloc de code défile : ses lignes ne sont
//! pas cachées, le curseur y va (RG-674). Sans egui (RG-19).

use std::sync::Arc;

use super::{block_height::BlockHeight, line::Line, line_kind::LineKind, outline};

#[cfg(test)]
#[path = "visible_lines_test.rs"]
mod visible_lines_test;

pub fn is_expanded(lines: &[Arc<Line>], block_start: usize) -> bool {
    matches!(lines[block_start].kind(), LineKind::Code(code) if code.is_expanded)
}

/// RG-671 : la hauteur choisie pour ce bloc, ou celle du réglage.
pub fn block_height(lines: &[Arc<Line>], block_start: usize, default: BlockHeight) -> BlockHeight {
    match lines[block_start].kind() {
        LineKind::Code(code) => code.height.unwrap_or(default),
        _ => default,
    }
}

/// RG-676
pub fn reduces(lines: &[Arc<Line>], block_start: usize) -> bool {
    matches!(lines[block_start].kind(), LineKind::Code(code) if code.reduces)
}

/// La ligne visible la plus proche au-dessus d'une ligne cachée. Rien si elle est visible.
pub fn shown_instead(lines: &[Arc<Line>], line: usize) -> Option<usize> {
    let closed = outline::ancestors(lines, line).filter(|above| lines[*above].kind().is_closed());
    // Le plus lointain : les autres sont cachés aussi.
    closed.last()
}

/// La ligne visible juste après celle-ci, visible elle aussi.
pub fn next(lines: &[Arc<Line>], line: usize) -> Option<usize> {
    let mut next = line + 1;
    if lines[line].kind().is_closed() {
        next = outline::element(lines, line).end;
    }
    (next < lines.len()).then_some(next)
}

#[cfg(test)]
fn previous(lines: &[Arc<Line>], line: usize) -> Option<usize> {
    let above = line.checked_sub(1)?;
    Some(shown_instead(lines, above).unwrap_or(above))
}
