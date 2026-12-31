//! Le bouton « ? » et sa bulle (F-83, RG-401, RG-413) : ce qui se met en forme en tapant, puis les gestes
//! qu'on ne devine pas.

use eframe::egui::{
    Button, Id, Popup, PopupCloseBehavior, RectAlign, RichText, ScrollArea, Ui, WidgetInfo,
    accesskit::Role,
};

use super::formatting_bar::LEAST_BUTTON;
use crate::{
    tools::notepad::{domain::settings::NotepadSettings, texts::Texts},
    ui::style,
};

mod gestures;
mod syntaxes;

/// La même pour les deux pages : la bulle ne bouge pas de l'une à l'autre (RG-435).
const WIDTH: f32 = 620.0;
/// Une icône, la même dans toutes les langues : le nom du bouton est « Aide ».
const HELP_ICON: &str = "?";
/// Entre la bulle et le bas de la fenêtre.
const MARGIN: f32 = 24.0;
/// Même si le bouton est tout en bas.
const LEAST_HEIGHT: f32 = 120.0;

#[derive(Clone, Copy, Default, PartialEq)]
enum HelpPage {
    #[default]
    Syntaxes,
    Gestures,
}

pub fn show(ui: &mut Ui, texts: &Texts, settings: &NotepadSettings) {
    let response =
        ui.add(Button::new(RichText::new(HELP_ICON).family(style::bold())).min_size(LEAST_BUTTON));
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &texts.help));
    let response = response.on_hover_text(&texts.help);
    Popup::from_toggle_button_response(&response)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        // Toujours sous le bouton, et alignée sur son bord droit : egui la placerait sinon selon la
        // hauteur de sa dernière page.
        .align(RectAlign::BOTTOM_END)
        .align_alternatives(&[])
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
            ui.set_width(WIDTH);
            let bottom = ui.ctx().content_rect().bottom() - MARGIN;
            let height = (bottom - ui.cursor().top()).max(LEAST_HEIGHT);
            // Dans une petite fenêtre, la page défile.
            ScrollArea::vertical()
                .id_salt(page == HelpPage::Syntaxes)
                .max_height(height)
                // egui donne au départ 400 points de haut à une bulle.
                .min_scrolled_height(height)
                .auto_shrink([false, true])
                .show(ui, |ui| match page {
                    HelpPage::Syntaxes => syntaxes::show(ui, texts),
                    HelpPage::Gestures => gestures::show(ui, texts, settings),
                });
        });
}
