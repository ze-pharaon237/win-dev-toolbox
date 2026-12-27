//! Le bandeau sous la barre de titre : ce que l'appli n'a pas pu lire ou enregistrer (RG-37, RG-41).

use eframe::egui::{
    Align, Button, Frame, Layout, Margin, Panel, RichText, Ui, WidgetInfo, accesskit::Role,
};
use egui_phosphor::regular as icons;

use crate::i18n::Language;

const PADDING: Margin = Margin::symmetric(16, 6);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Notice {
    FolderReadOnly,
    SettingsSetAside,
    SettingsStuck,
    SettingsNotSaved,
    FolderNotOpened,
}

impl Notice {
    fn text(self, language: Language) -> &'static str {
        let texts = &language.texts().notices;
        match self {
            Self::FolderReadOnly => &texts.folder_read_only,
            Self::SettingsSetAside => &texts.settings_set_aside,
            Self::SettingsStuck => &texts.settings_stuck,
            Self::SettingsNotSaved => &texts.settings_not_saved,
            Self::FolderNotOpened => &texts.folder_not_opened,
        }
    }
}

/// Ajoute un message, sauf s'il est déjà affiché.
pub fn add(notices: &mut Vec<Notice>, notice: Notice) {
    if !notices.contains(&notice) {
        notices.push(notice);
    }
}

/// Une ligne par message, avec une croix pour le masquer.
pub fn show(ui: &mut Ui, notices: &mut Vec<Notice>, language: Language) {
    if notices.is_empty() {
        return;
    }
    let frame = Frame::new()
        .fill(ui.visuals().window_fill)
        .inner_margin(PADDING);
    Panel::top("notices")
        .resizable(false)
        .frame(frame)
        .show(ui, |ui| {
            notices.retain(|notice| !row(ui, notice.text(language), language));
        });
}

/// Rend vrai si la croix est cliquée.
fn row(ui: &mut Ui, text: &str, language: Language) -> bool {
    let color = ui.visuals().warn_fg_color;
    let dismiss = &language.texts().notices.dismiss;
    ui.horizontal(|ui| {
        ui.label(RichText::new(icons::WARNING).color(color));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let close = ui.add(Button::new(icons::X).frame(false));
            // La croix est une icône : son nom sert au lecteur d'écran et au survol.
            close.widget_info(|| WidgetInfo::labeled(Role::Button, true, dismiss));
            let clicked = close.on_hover_text(dismiss).clicked();
            // Le texte prend le reste de la largeur, et passe à la ligne au besoin.
            ui.with_layout(
                Layout::left_to_right(Align::Center).with_main_wrap(true),
                |ui| {
                    ui.label(RichText::new(text).color(color));
                },
            );
            clicked
        })
        .inner
    })
    .inner
}
