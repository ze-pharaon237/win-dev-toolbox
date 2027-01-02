//! Une case à cocher avec son texte (RG-700), et son dessin seul, pour les tâches du bloc-notes. Dans ce
//! cas, la zone du clic et le nom lu par un lecteur d'écran restent chez l'appelant.

use eframe::egui::{
    Align2, FontId, Painter, Rect, Response, Stroke, StrokeKind, Ui, Visuals, WidgetInfo,
    accesskit::Role, vec2,
};
use egui_phosphor::regular as icons;

use super::marked_text;

pub(super) const SIZE: f32 = 16.0;
const RADIUS: f32 = 4.0;
pub(super) const EDGE: f32 = 1.5;
/// Ce qui reste de la couleur d'une case qui ne se coche pas.
const DISABLED: f32 = 0.4;

/// Un clic sur la case ou sur son texte change sa valeur.
pub fn show(ui: &mut Ui, is_checked: &mut bool, text: &str) -> Response {
    let (mark, mut response) = marked_text::show(ui, text);
    if response.clicked() {
        *is_checked = !*is_checked;
        response.mark_changed();
    }
    let is_enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::selected(Role::CheckBox, is_enabled, *is_checked, text));
    let look = Checkbox {
        is_checked: *is_checked,
        is_hovered: response.hovered(),
        is_enabled,
    };
    look.paint(ui.painter(), ui.visuals(), mark);
    response
}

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
