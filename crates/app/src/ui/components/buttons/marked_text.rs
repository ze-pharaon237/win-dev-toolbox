//! Ce qu'une case à cocher et un bouton radio ont en commun : une marque, puis un texte (RG-700).

use eframe::egui::{
    CursorIcon, Rect, Response, Sense, StrokeKind, TextStyle, Ui, WidgetText, vec2,
};

use super::checkbox::SIZE;

const FOCUS_GAP: f32 = 2.0;

/// Rend la place de la marque, que l'appelant dessine, et la réponse de l'ensemble.
pub fn show(ui: &mut Ui, text: &str) -> (Rect, Response) {
    let left = SIZE + ui.spacing().icon_spacing;
    let room = ui.available_width() - left;
    let galley = WidgetText::from(text).into_galley(ui, None, room, TextStyle::Button);
    let height = galley.size().y.max(ui.spacing().interact_size.y);
    let size = vec2(left + galley.size().x, height);
    let (place, response) = ui.allocate_exact_size(size, Sense::click());
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    let at = place.left_center() + vec2(left, -galley.size().y / 2.0);
    ui.painter().galley(at, galley, ui.visuals().text_color());
    let mark = Rect::from_center_size(
        place.left_center() + vec2(SIZE / 2.0, 0.0),
        vec2(SIZE, SIZE),
    );
    if response.has_focus() {
        // RG-703
        let (edge, inside) = (ui.visuals().widgets.active.bg_stroke, StrokeKind::Outside);
        let around = mark.expand(FOCUS_GAP);
        ui.painter().rect_stroke(around, 5.0, edge, inside);
    }
    (mark, response)
}
