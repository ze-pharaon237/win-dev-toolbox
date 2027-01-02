//! Un menu déroulant, avec le fond d'un champ et la même flèche que les autres menus (RG-700).

use eframe::egui::{
    Align2, ComboBox, CursorIcon, FontId, InnerResponse, Rect, Ui, style::WidgetVisuals,
};
use egui_phosphor::regular as icons;

const ARROW: f32 = 14.0;

pub fn show<R>(
    ui: &mut Ui,
    list: ComboBox,
    content: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<Option<R>> {
    ui.scope(|ui| {
        let visuals = ui.visuals_mut();
        visuals.widgets.inactive.weak_bg_fill = visuals.extreme_bg_color;
        let mut shown = list.icon(paint_arrow).show_ui(ui, content);
        shown.response = shown.response.on_hover_cursor(CursorIcon::PointingHand);
        shown
    })
    .inner
}

fn paint_arrow(ui: &Ui, place: Rect, _look: &WidgetVisuals, _is_open: bool) {
    let (font, color) = (FontId::proportional(ARROW), ui.visuals().weak_text_color());
    let center = Align2::CENTER_CENTER;
    ui.painter()
        .text(place.center(), center, icons::CARET_DOWN, font, color);
}
