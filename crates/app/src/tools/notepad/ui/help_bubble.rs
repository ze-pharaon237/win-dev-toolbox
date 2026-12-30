//! Le bouton « ? » et sa bulle (F-83, RG-401, RG-413) : ce qui se met en forme en tapant, puis les gestes
//! qu'on ne devine pas.

use eframe::egui::{Button, Id, Popup, PopupCloseBehavior, Ui, WidgetInfo, accesskit::Role};
use egui_phosphor::regular as icons;

use super::formatting_bar::LEAST_BUTTON;
use crate::tools::notepad::{domain::settings::NotepadSettings, texts::Texts};

mod gestures;
mod syntaxes;

const WIDTH: f32 = 430.0;

#[derive(Clone, Copy, Default, PartialEq)]
enum HelpPage {
    #[default]
    Syntaxes,
    Gestures,
}

pub fn show(ui: &mut Ui, texts: &Texts, settings: &NotepadSettings) {
    let response = ui.add(Button::new(icons::QUESTION).min_size(LEAST_BUTTON));
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &texts.help));
    let response = response.on_hover_text(&texts.help);
    Popup::from_toggle_button_response(&response)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .width(WIDTH)
        .show(|ui| {
            // La page choisie reste la même tant que l'appli est ouverte.
            let id = Id::unique("notepad_help_page");
            let mut page: HelpPage = ui.data_mut(|data| data.get_temp(id)).unwrap_or_default();
            ui.horizontal(|ui| {
                for (value, name) in [
                    (HelpPage::Syntaxes, &texts.typing_page),
                    (HelpPage::Gestures, &texts.gesture_page),
                ] {
                    let button = Button::selectable(page == value, name).min_size(LEAST_BUTTON);
                    if ui.add(button.frame_when_inactive(true)).clicked() {
                        page = value;
                    }
                }
            });
            ui.data_mut(|data| data.insert_temp(id, page));
            match page {
                HelpPage::Syntaxes => syntaxes::show(ui, texts),
                HelpPage::Gestures => gestures::show(ui, texts, settings),
            }
        });
}
