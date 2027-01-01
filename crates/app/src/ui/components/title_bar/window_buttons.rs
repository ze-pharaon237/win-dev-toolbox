//! Réduire, agrandir et fermer, à droite de la barre de titre (RG-64).

use eframe::egui::{Ui, ViewportCommand};
use egui_phosphor::regular as icons;

use super::title_bar_button::TitleBarButton;
use crate::{core::i18n::Language, system::window};

/// RG-64 : les trois boutons d'une fenêtre Windows.
pub fn show(ui: &mut Ui, language: Language) {
    let texts = &language.texts().bar;
    if TitleBarButton::window(icons::MINUS, &texts.minimize)
        .show(ui)
        .clicked()
    {
        ui.ctx().send_viewport_cmd(ViewportCommand::Minimized(true));
    }
    let (icon, label) = if window::is_maximized(ui) {
        (icons::COPY_SIMPLE, &texts.restore)
    } else {
        (icons::SQUARE, &texts.maximize)
    };
    if TitleBarButton::window(icon, label).show(ui).clicked() {
        toggle_maximized(ui);
    }
    if TitleBarButton::window(icons::X, &language.texts().common.close)
        .danger()
        .show(ui)
        .clicked()
    {
        ui.ctx().send_viewport_cmd(ViewportCommand::Close);
    }
}

pub fn toggle_maximized(ui: &Ui) {
    let maximized = window::is_maximized(ui);
    ui.ctx()
        .send_viewport_cmd(ViewportCommand::Maximized(!maximized));
}
