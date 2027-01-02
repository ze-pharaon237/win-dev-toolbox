//! La barre sous un titre (RG-690), dans une note et dans les réglages.

use eframe::egui::{Painter, Rangef, Stroke, Visuals};

use super::note_editor::line_room::TITLE_BAR_SPACE;

const THICKNESS: f32 = 1.0;

/// `bottom` : le bas du texte. `zoom` vaut 1 à 100 %.
pub fn paint(painter: &Painter, visuals: &Visuals, across: Rangef, bottom: f32, zoom: f32) {
    let color = visuals.widgets.noninteractive.bg_stroke.color;
    let y = bottom + TITLE_BAR_SPACE * zoom / 2.0;
    painter.hline(across, y, Stroke::new(THICKNESS, color));
}
