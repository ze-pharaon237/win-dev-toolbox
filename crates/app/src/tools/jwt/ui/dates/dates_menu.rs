//! Le bouton « Dates » du bloc « Contenu » (RG-126).

use eframe::egui::{Ui, WidgetInfo, accesskit::Role, containers::menu::MenuButton};
use egui_phosphor::regular as icons;

use crate::{
    tools::jwt::{domain::token::dates::Lifetime, texts::Texts},
    ui::components::buttons::icon_button,
};

/// Rend le choix cliqué.
pub fn show(ui: &mut Ui, texts: &Texts, is_enabled: bool) -> Option<Lifetime> {
    let mut chosen = None;
    ui.add_enabled_ui(is_enabled, |ui| {
        let button = icon_button::plain(ui, icons::CALENDAR_DOTS);
        let (response, _) = MenuButton::from_button(button).ui(ui, |ui| {
            for lifetime in Lifetime::ALL {
                let text = match lifetime {
                    Lifetime::OneHour => &texts.one_hour,
                    Lifetime::OneDay => &texts.one_day,
                    Lifetime::AlreadyExpired => &texts.already_expired,
                };
                if ui.button(text).clicked() {
                    chosen = Some(lifetime);
                    ui.close();
                }
            }
        });
        response.widget_info(|| WidgetInfo::labeled(Role::Button, is_enabled, &texts.dates));
        response.on_hover_text(&texts.dates);
    });
    chosen
}
