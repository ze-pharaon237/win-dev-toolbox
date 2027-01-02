//! Le bouton qui masque ou affiche le panneau de gauche d'un outil (RG-729).

use eframe::egui::{Button, RichText, Ui, WidgetInfo, accesskit::Role, vec2};
use egui_phosphor::regular as icons;

const ICON_SIZE: f32 = 18.0;
const SIZE: f32 = 30.0;

/// Le même dessin à la même place : il a un fond quand le panneau est affiché.
pub fn show(ui: &mut Ui, is_open: bool, text: &str) -> bool {
    let visuals = ui.visuals();
    let (color, fill) = if is_open {
        (visuals.text_color(), visuals.faint_bg_color)
    } else {
        (visuals.weak_text_color(), visuals.window_fill)
    };
    let icon = RichText::new(icons::SIDEBAR_SIMPLE)
        .size(ICON_SIZE)
        .color(color);
    let mut button = Button::new(icon).small().min_size(vec2(SIZE, SIZE));
    if is_open {
        button = button.fill(fill);
    } else {
        button = button.frame_when_inactive(false);
    }
    let response = ui.add(button);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, text));
    response.on_hover_text(text).clicked()
}
