//! Le dessin d'une case à cocher. La zone du clic et le nom lu par un lecteur d'écran restent chez
//! l'appelant : ils changent d'un endroit à l'autre.

use eframe::egui::{Align2, FontId, Painter, Rect, Stroke, StrokeKind, Visuals, vec2};
use egui_phosphor::regular as icons;

const SIZE: f32 = 16.0;
const RADIUS: f32 = 4.0;
const EDGE: f32 = 1.5;
/// Ce qui reste de la couleur d'une case qui ne se coche pas.
const DISABLED: f32 = 0.4;

#[derive(Clone, Copy)]
pub struct Checkbox {
    pub is_checked: bool,
    pub is_hovered: bool,
    pub is_enabled: bool,
}

impl Checkbox {
    /// Au milieu de `zone`.
    pub fn paint(self, painter: &Painter, visuals: &Visuals, zone: Rect) {
        self.paint_zoomed(painter, visuals, zone, 1.0);
    }

    /// `zoom` vaut 1 pour la taille ordinaire.
    pub fn paint_zoomed(self, painter: &Painter, visuals: &Visuals, zone: Rect, zoom: f32) {
        let size = SIZE * zoom;
        let place = Rect::from_center_size(zone.center(), vec2(size, size));
        if !self.is_checked {
            let color = if !self.is_enabled {
                visuals.weak_text_color().gamma_multiply(DISABLED)
            } else if self.is_hovered {
                visuals.strong_text_color()
            } else {
                visuals.weak_text_color()
            };
            let edge = Stroke::new(EDGE, color);
            painter.rect_stroke(place, RADIUS, edge, StrokeKind::Inside);
            return;
        }
        let selection = visuals.selection;
        painter.rect_filled(place, RADIUS, selection.bg_fill);
        let font = FontId::proportional((SIZE - 3.0) * zoom);
        let color = selection.stroke.color;
        let center = place.center();
        painter.text(center, Align2::CENTER_CENTER, icons::CHECK, font, color);
    }
}
