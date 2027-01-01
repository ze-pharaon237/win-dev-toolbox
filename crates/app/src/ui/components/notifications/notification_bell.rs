//! La cloche de la barre de titre, avec le nombre de notifications non lues, et son panneau (RG-32).

use eframe::egui::{Button, Popup, PopupCloseBehavior, RichText, ScrollArea, Ui};
use egui_phosphor::regular as icons;

use super::notification_text;
use crate::{
    core::{i18n::Language, notifications::Notifications},
    ui::{
        components::title_bar::title_bar_button::{Mark, TitleBarButton},
        style,
    },
};

const WIDTH: f32 = 340.0;
const MAX_HEIGHT: f32 = 360.0;

/// Rend l'outil à ouvrir si une notification est cliquée. RG-32 : ouvrir le panneau n'en rend aucune
/// lue.
pub fn show(ui: &mut Ui, notifications: &Notifications, language: Language) -> Option<usize> {
    let texts = &language.texts().notifications;
    let unread = notifications.unread();
    let label = match unread {
        0 => texts.title.clone(),
        1 => texts.one_unread.clone(),
        _ => texts.many_unread.replace("{count}", &unread.to_string()),
    };
    let mark = (unread > 0).then_some(Mark::Count(unread));
    let bell = TitleBarButton::new(icons::BELL, &label)
        .marked(mark)
        .show(ui);
    let mut opened = None;
    Popup::from_toggle_button_response(&bell)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            ui.set_width(WIDTH);
            ui.label(RichText::new(&texts.title).size(style::SECTION_TITLE_SIZE));
            if notifications.all().len() == 0 {
                ui.weak(&texts.none);
            }
            let area = ScrollArea::vertical().max_height(MAX_HEIGHT);
            area.show(ui, |ui| {
                for notification in notifications.all() {
                    ui.separator();
                    // Écrit en toutes lettres, et pas seulement montré par une couleur.
                    let state = (!notification.is_read).then_some(&*texts.unread);
                    let text = notification_text::lay_out(ui, notification, language, state);
                    let row = Button::new(text).wrap().frame_when_inactive(false);
                    if ui.add(row).clicked() {
                        opened = Some(notification.tool);
                        ui.close();
                    }
                }
            });
        });
    opened
}
