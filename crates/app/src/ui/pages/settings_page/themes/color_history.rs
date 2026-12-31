//! Les valeurs précédentes d'une couleur, dans une liste déroulante (RG-606).

use eframe::egui::{
    Button, ScrollArea, Ui, WidgetInfo, accesskit::Role as WidgetRole, color_picker, vec2,
};
use egui_phosphor::regular as icons;

use crate::{
    core::{
        i18n::ThemeTexts,
        themes::{self, Rgb},
    },
    ui::theme,
};

const MAX_HEIGHT: f32 = 300.0;
const SAMPLE: f32 = 18.0;

/// `name` : celui de la couleur. Rend la valeur cliquée.
pub fn show(
    ui: &mut Ui,
    history: &[Rgb],
    current: Rgb,
    name: &str,
    texts: &ThemeTexts,
) -> Option<Rgb> {
    let mut clicked = None;
    ui.add_enabled_ui(!history.is_empty(), |ui| {
        let menu = ui.menu_button(icons::CLOCK_COUNTER_CLOCKWISE, |ui| {
            ScrollArea::vertical()
                .max_height(MAX_HEIGHT)
                .show(ui, |ui| {
                    for rgb in history {
                        ui.horizontal(|ui| {
                            color_picker::show_color(ui, theme::color(*rgb), vec2(SAMPLE, SAMPLE));
                            let button = Button::selectable(*rgb == current, themes::to_hex(*rgb));
                            if ui.add(button).clicked() {
                                clicked = Some(*rgb);
                                ui.close();
                            }
                        });
                    }
                });
        });
        let label = texts.history_of.replace("{name}", name);
        let is_enabled = !history.is_empty();
        let response = menu.response;
        response.widget_info(|| WidgetInfo::labeled(WidgetRole::Button, is_enabled, &label));
        response
            .on_hover_text(&texts.history)
            .on_disabled_hover_text(&texts.no_history);
    });
    clicked.filter(|rgb| *rgb != current)
}
