//! Un interrupteur, pour un réglage qui n'a que deux réponses : oui ou non (RG-695).

use eframe::egui::{
    CursorIcon, Rect, Sense, Stroke, StrokeKind, Ui, WidgetInfo, accesskit::Role, lerp, pos2, vec2,
};

#[cfg(test)]
#[path = "switch_test.rs"]
mod switch_test;

pub const WIDTH: f32 = 38.0;
const HEIGHT: f32 = 20.0;
const KNOB_RADIUS: f32 = 7.0;
/// Entre le bord et le rond.
const INSET: f32 = 3.0;
/// RG-704 : en secondes.
const SLIDE: f32 = 0.15;

/// `name` : celui du réglage, pour un lecteur d'écran. Rend la nouvelle réponse après un clic. Le rond suit
/// `is_on` : il ne bouge donc pas tant que l'appelant garde l'ancienne.
pub fn show(ui: &mut Ui, name: &str, is_on: bool) -> Option<bool> {
    let size = vec2(WIDTH, ui.spacing().interact_size.y);
    let (zone, response) = ui.allocate_exact_size(size, Sense::click());
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    let is_enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::selected(Role::Switch, is_enabled, is_on, name));

    let place = Rect::from_center_size(zone.center(), vec2(WIDTH, HEIGHT));
    let radius = HEIGHT / 2.0;
    let slide = ui
        .ctx()
        .animate_bool_with_time(response.id.with("slide"), is_on, SLIDE);
    let (visuals, painter) = (ui.visuals(), ui.painter());
    let knob = if is_on {
        painter.rect_filled(place, radius, visuals.selection.bg_fill);
        visuals.selection.stroke.color
    } else {
        let color = if response.hovered() {
            visuals.text_color()
        } else {
            visuals.weak_text_color()
        };
        let fill = visuals.widgets.hovered.weak_bg_fill;
        let edge = Stroke::new(1.0, color);
        painter.rect(place, radius, fill, edge, StrokeKind::Inside);
        color
    };
    let margin = INSET + KNOB_RADIUS;
    let x = lerp(place.left() + margin..=place.right() - margin, slide);
    painter.circle_filled(pos2(x, place.center().y), KNOB_RADIUS, knob);
    if response.has_focus() {
        // À l'extérieur : allumé, l'interrupteur a déjà la couleur de cette bordure.
        let edge = visuals.widgets.active.bg_stroke;
        let around = place.expand(2.0);
        painter.rect_stroke(around, radius + 2.0, edge, StrokeKind::Outside);
    }
    response.clicked().then_some(!is_on)
}
