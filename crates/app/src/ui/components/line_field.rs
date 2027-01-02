//! Un champ sur une ligne, avec la bordure de la couleur d'accent quand il a le clavier (RG-712).

use eframe::egui::{Response, StrokeKind, TextEdit, Ui};

pub fn add(ui: &mut Ui, field: TextEdit<'_>) -> Response {
    let response = ui.add(field);
    if response.has_focus() {
        let look = ui.visuals().widgets.active;
        let (radius, inside) = (look.corner_radius, StrokeKind::Inside);
        ui.painter()
            .rect_stroke(response.rect, radius, look.bg_stroke, inside);
    }
    response
}
