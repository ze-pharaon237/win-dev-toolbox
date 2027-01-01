//! Les numéros de ligne, à gauche du texte (RG-155).

use eframe::egui::{Align2, FontId, Rect, TextStyle, Ui, pos2, vec2};

use super::RADIUS;
use crate::ui::theme::{self, Color};

/// Autour d'un numéro marqué.
const MARK_PADDING: f32 = 3.0;
/// Entre un numéro de ligne et le texte.
const NUMBER_GAP: f32 = 16.0;
/// La place de deux chiffres au moins : le texte ne se décale pas à la dixième ligne.
const MIN_DIGITS: usize = 2;
/// RG-582 : plus petit que le texte.
const SCALE: f32 = 0.85;
/// RG-583 : ceux d'un bloc de code.
const SMALL_SCALE: f32 = 0.75;

fn font(ui: &Ui, scale: f32) -> FontId {
    let mut font = TextStyle::Monospace.resolve(ui.style());
    font.size *= scale;
    font
}

/// La place à garder pour les numéros de `count` lignes.
pub fn width(ui: &Ui, count: usize) -> f32 {
    let digits = count.to_string().len().max(MIN_DIGITS);
    let font = font(ui, SCALE);
    let digit = ui.fonts_mut(|fonts| fonts.glyph_width(&font, '0'));
    digits as f32 * digit + NUMBER_GAP
}

pub fn count_breaks(text: &str) -> usize {
    text.bytes().filter(|byte| *byte == b'\n').count()
}

/// `row` est la première rangée de la ligne. Une ligne trop longue, coupée à l'écran, n'a
/// qu'un numéro.
pub fn show_number(ui: &Ui, visible: Rect, row: Rect, number: usize) {
    let color = theme::line_number(ui.visuals());
    paint(ui, visible, row, number, (SCALE, color));
}

/// RG-583 : dans un bloc de code, qui a ce fond.
pub fn show_small_number(ui: &Ui, visible: Rect, row: Rect, number: usize, fill: Color) {
    let color = theme::block_line_number(ui.visuals(), fill);
    paint(ui, visible, row, number, (SMALL_SCALE, color));
}

fn paint(ui: &Ui, visible: Rect, row: Rect, number: usize, (scale, color): (f32, Color)) {
    let font = font(ui, scale);
    let at = pos2(row.left() - NUMBER_GAP, row.center().y);
    let painter = ui.painter().with_clip_rect(visible);
    painter.text(at, Align2::RIGHT_CENTER, number, font, color);
}

/// Une ligne qui a une erreur : son numéro est sur un fond, pas seulement d'une autre couleur (RG-02).
pub fn show_marked_number(ui: &Ui, visible: Rect, row: Rect, number: usize) {
    let font = font(ui, SCALE);
    let visuals = ui.visuals();
    let painter = ui.painter().with_clip_rect(visible);
    let galley = painter.layout_no_wrap(number.to_string(), font, visuals.panel_fill);
    let at = pos2(row.left() - NUMBER_GAP, row.center().y);
    let place = Align2::RIGHT_CENTER.anchor_size(at, galley.size());
    let fill = visuals.error_fg_color;
    painter.rect_filled(place.expand2(vec2(MARK_PADDING, 0.0)), RADIUS, fill);
    painter.galley(place.min, galley, visuals.panel_fill);
}
