//! Les lignes cachées par un accordéon replié (RG-337) ou par un long bloc de code (RG-344).
//! Sans egui (RG-19).

use std::sync::Arc;

use super::{line::Line, line_kind::LineKind, outline};

#[cfg(test)]
#[path = "visible_lines_test.rs"]
mod visible_lines_test;

/// RG-344 : un bloc plus long n'en montre pas plus. RG-434 : le réglage de départ.
pub const SHORT_BLOCK: usize = 20;

pub fn is_expanded(lines: &[Arc<Line>], block_start: usize) -> bool {
    matches!(lines[block_start].kind(), LineKind::Code(code) if code.is_expanded)
}

/// La ligne visible la plus proche au-dessus d'une ligne cachée. Rien si elle est visible.
/// `short` : ce qu'un long bloc montre.
pub fn shown_instead(lines: &[Arc<Line>], line: usize, short: usize) -> Option<usize> {
    let closed = outline::ancestors(lines, line).filter(|above| lines[*above].kind().is_closed());
    // Le plus lointain : les autres sont cachés aussi.
    closed
        .last()
        .or_else(|| last_of_short_block(lines, line, short))
}

fn last_of_short_block(lines: &[Arc<Line>], line: usize, short: usize) -> Option<usize> {
    if !lines[line].kind().is_code() {
        return None;
    }
    let block = outline::block(lines, line);
    let is_hidden = line - block.start >= short && !is_expanded(lines, block.start);
    is_hidden.then(|| block.start + short - 1)
}

/// La ligne visible juste après celle-ci, visible elle aussi.
pub fn next(lines: &[Arc<Line>], line: usize, short: usize) -> Option<usize> {
    let mut next = line + 1;
    if lines[line].kind().is_closed() {
        next = outline::element(lines, line).end;
    } else if next < lines.len() && last_of_short_block(lines, next, short) == Some(line) {
        next = outline::block_end(lines, next);
    }
    (next < lines.len()).then_some(next)
}

#[cfg(test)]
fn previous(lines: &[Arc<Line>], line: usize, short: usize) -> Option<usize> {
    let above = line.checked_sub(1)?;
    Some(shown_instead(lines, above, short).unwrap_or(above))
}

/// Quelque chose est caché juste sous cette ligne visible.
pub fn hides_content(lines: &[Arc<Line>], line: usize, short: usize) -> bool {
    next(lines, line, short).unwrap_or(lines.len()) > line + 1
}
