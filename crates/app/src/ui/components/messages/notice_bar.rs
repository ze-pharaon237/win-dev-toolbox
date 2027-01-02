//! Le bandeau sous la barre de titre : ce que l'appli n'a pas pu lire ou enregistrer (RG-37, RG-41),
//! les mises à jour (RG-749, RG-52, RG-54), et la fin d'une restauration (RG-775).

use std::borrow::Cow;

use eframe::egui::{
    Align, Button, Frame, Layout, Margin, Panel, RichText, Ui, WidgetInfo, accesskit::Role,
};
use egui_phosphor::regular as icons;

use update_protocol::{Failure, Version};

use crate::core::i18n::{Language, with_version};

const PADDING: Margin = Margin::symmetric(16, 6);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Notice {
    FolderReadOnly,
    SettingsSetAside,
    SettingsStuck,
    SettingsNotSaved,
    FolderNotOpened,
    /// RG-161
    ContentNotSaved,
    /// RG-610
    ThemeMissing,
    UpdateAvailable(Version),
    /// RG-750
    UpdateReady(Version),
    UpdateSearchFailed(Failure),
    UpdateNotInstalled,
    /// RG-775
    Restored,
    PreviousDataPutBack,
}

impl Notice {
    fn text(self, language: Language) -> Cow<'static, str> {
        let texts = &language.texts().notices;
        let text = match self {
            Self::FolderReadOnly => &texts.folder_read_only,
            Self::SettingsSetAside => &texts.settings_set_aside,
            Self::SettingsStuck => &texts.settings_stuck,
            Self::SettingsNotSaved => &texts.settings_not_saved,
            Self::FolderNotOpened => &texts.folder_not_opened,
            Self::ContentNotSaved => &texts.content_not_saved,
            Self::ThemeMissing => &texts.theme_missing,
            Self::UpdateAvailable(version) => {
                return with_version(&texts.update_available, version).into();
            }
            Self::UpdateReady(version) => {
                return with_version(&texts.update_ready, version).into();
            }
            Self::UpdateSearchFailed(failure) => language.texts().update_failures.of(failure),
            Self::UpdateNotInstalled => &texts.update_not_installed,
            Self::Restored => &texts.restored,
            Self::PreviousDataPutBack => &texts.put_back,
        };
        text.into()
    }

    /// Une nouvelle recherche remplace le message de la précédente.
    pub fn is_about_updates(self) -> bool {
        matches!(
            self,
            Self::UpdateAvailable(_)
                | Self::UpdateReady(_)
                | Self::UpdateSearchFailed(_)
                | Self::UpdateNotInstalled
        )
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
            notices.retain(|notice| !row(ui, *notice, language));
        });
}

/// Rend vrai si la croix est cliquée.
fn row(ui: &mut Ui, notice: Notice, language: Language) -> bool {
    let text = notice.text(language);
    // Une nouvelle version ou une restauration réussie est une information, pas un problème.
    let (icon, color) = match notice {
        Notice::UpdateAvailable(_) | Notice::UpdateReady(_) | Notice::Restored => {
            (icons::INFO, ui.visuals().hyperlink_color)
        }
        _ => (icons::WARNING, ui.visuals().warn_fg_color),
    };
    let dismiss = &language.texts().common.hide_message;
    ui.horizontal(|ui| {
        ui.label(RichText::new(icon).color(color));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let close = ui.add(Button::new(icons::X).frame(false));
            // La croix est une icône : son nom sert au lecteur d'écran et au survol.
            close.widget_info(|| WidgetInfo::labeled(Role::Button, true, dismiss));
            let clicked = close.on_hover_text(dismiss).clicked();
            // Le texte prend le reste de la largeur, et passe à la ligne au besoin.
            ui.with_layout(
                Layout::left_to_right(Align::Center).with_main_wrap(true),
                |ui| {
                    ui.label(RichText::new(&*text).color(color));
                },
            );
            clicked
        })
        .inner
    })
    .inner
}
