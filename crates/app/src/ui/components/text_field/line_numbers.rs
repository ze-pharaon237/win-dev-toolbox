//! Les numéros de ligne, à gauche du texte (RG-155).

use eframe::egui::{Align2, Rect, TextStyle, Ui, pos2};

/// Entre un numéro de ligne et le texte.
const NUMBER_GAP: f32 = 10.0;
/// La place de deux chiffres au moins : le texte ne se décale pas à la dixième ligne.
const MIN_DIGITS: usize = 2;

/// La place à garder pour les numéros de `count` lignes.
pub fn width(ui: &Ui, count: usize) -> f32 {
    let digits = count.to_string().len().max(MIN_DIGITS);
    let font = TextStyle::Monospace.resolve(ui.style());
    let digit = ui.fonts_mut(|fonts| fonts.glyph_width(&font, '0'));
    digits as f32 * digit + NUMBER_GAP
}

pub fn count_breaks(text: &str) -> usize {
    text.bytes().filter(|byte| *byte == b'\n').count()
}

/// `row` est la première rangée de la ligne. Une ligne trop longue, coupée à l'écran, n'a
/// qu'un numéro.
pub fn show_number(ui: &Ui, visible: Rect, row: Rect, number: usize) {
    let font = TextStyle::Monospace.resolve(ui.style());
    let at = pos2(row.left() - NUMBER_GAP, row.center().y);
    let color = ui.visuals().weak_text_color();
    let painter = ui.painter().with_clip_rect(visible);
    painter.text(at, Align2::RIGHT_CENTER, number, font, color);
}
