//! La liste déroulante des anciens tokens de la page (RG-130, RG-164, RG-168).

use eframe::egui::{
    Align, Button, Layout, RichText, ScrollArea, Ui, WidgetInfo, accesskit::Role,
    containers::menu::MenuButton,
};
use egui_phosphor::regular as icons;

use crate::ui::components::buttons::icon_button::Look;
use crate::{
    tools::jwt::{domain::pages::old_tokens::OldTokens, texts::Texts, ui::actions::Action},
    ui::components::buttons::icon_button,
};

const WIDTH: f32 = 260.0;
const MAX_HEIGHT: f32 = 320.0;

/// Rend l'ancien token à reprendre, ou à supprimer.
pub fn show(ui: &mut Ui, texts: &Texts, old_tokens: &OldTokens, now: i64) -> Option<Action> {
    let mut chosen = None;
    let count = old_tokens.iter().len();
    ui.add_enabled_ui(count > 0, |ui| {
        let name = texts.old_tokens.replace("{count}", &count.to_string());
        // RG-716 : seulement leur nombre. Leur nom est lu par un lecteur d'écran.
        let icon = icons::CLOCK_COUNTER_CLOCKWISE;
        let text = format!("{icon} {count} {}", icons::CARET_DOWN);
        let button = Button::new(RichText::new(text).weak()).small();
        let button = MenuButton::from_button(button.frame_when_inactive(false));
        let (response, _) = button.ui(ui, |ui| {
            ui.set_width(WIDTH);
            ScrollArea::vertical()
                .max_height(MAX_HEIGHT)
                .show(ui, |ui| {
                    for (index, old) in old_tokens.iter().enumerate() {
                        let time = texts.replaced_at(old.replaced_at, now);
                        let text = format!("{time}   …{}", old.end());
                        ui.horizontal(|ui| {
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                // La ligne entière nomme son bouton, pour un lecteur d'écran.
                                let is_removed = icon_button::styled(
                                    ui,
                                    icons::X,
                                    &texts.common().delete,
                                    Some(&text),
                                    true,
                                    Look::ListRemoval,
                                );
                                if is_removed {
                                    chosen = Some(Action::ForgetOld(index));
                                }
                                let width = ui.available_width();
                                let row =
                                    Button::new(&text).truncate().min_size([width, 0.0].into());
                                if ui.add(row).clicked() {
                                    chosen = Some(Action::Restore(index));
                                    ui.close();
                                }
                            });
                        });
                    }
                });
        });
        response.widget_info(|| WidgetInfo::labeled(Role::Button, count > 0, &name));
        response.on_hover_text(&texts.old_tokens_help);
    });
    chosen
}
