//! Les numéros de ligne, à gauche du texte (RG-155).

use eframe::egui::{Align2, Rect, TextStyle, Ui, pos2, vec2};

use super::RADIUS;

/// Autour d'un numéro marqué.
const MARK_PADDING: f32 = 3.0;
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

/// Une ligne qui a une erreur : son numéro est sur un fond, pas seulement d'une autre couleur (RG-02).
pub fn show_marked_number(ui: &Ui, visible: Rect, row: Rect, number: usize) {
    let font = TextStyle::Monospace.resolve(ui.style());
    let visuals = ui.visuals();
    let painter = ui.painter().with_clip_rect(visible);
    let galley = painter.layout_no_wrap(number.to_string(), font, visuals.panel_fill);
    let at = pos2(row.left() - NUMBER_GAP, row.center().y);
    let place = Align2::RIGHT_CENTER.anchor_size(at, galley.size());
    let fill = visuals.error_fg_color;
    painter.rect_filled(place.expand2(vec2(MARK_PADDING, 0.0)), RADIUS, fill);
    painter.galley(place.min, galley, visuals.panel_fill);
}
