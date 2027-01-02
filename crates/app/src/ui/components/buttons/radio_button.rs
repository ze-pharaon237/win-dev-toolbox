//! Un bouton radio avec son texte (RG-700).

use eframe::egui::{Response, Stroke, Ui, WidgetInfo, accesskit::Role};

use super::{
    checkbox::{EDGE, SIZE},
    marked_text,
};

const DOT: f32 = 3.0;

pub fn show(ui: &mut Ui, is_chosen: bool, text: &str) -> Response {
    let (mark, response) = marked_text::show(ui, text);
    let is_enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::selected(Role::RadioButton, is_enabled, is_chosen, text));
    let (visuals, painter) = (ui.visuals(), ui.painter());
    let (center, radius) = (mark.center(), SIZE / 2.0);
    if is_chosen {
        painter.circle_filled(center, radius, visuals.selection.bg_fill);
        painter.circle_filled(center, DOT, visuals.selection.stroke.color);
    } else {
        let color = if response.hovered() {
            visuals.strong_text_color()
        } else {
            visuals.weak_text_color()
        };
        painter.circle_stroke(center, radius - EDGE / 2.0, Stroke::new(EDGE, color));
    }
    response
}

/// Une précision sous son texte, et alignée avec lui.
pub fn show_detail(ui: &mut Ui, text: &str) {
    ui.horizontal(|ui| {
        ui.add_space(SIZE + ui.spacing().icon_spacing - ui.spacing().item_spacing.x);
        ui.vertical(|ui| ui.weak(text));
    });
}

/// Le même, qui change lui-même la valeur choisie.
pub fn value<T: PartialEq>(ui: &mut Ui, current: &mut T, value: T, text: &str) -> Response {
    let response = show(ui, *current == value, text);
    if response.clicked() {
        *current = value;
    }
    response
}
