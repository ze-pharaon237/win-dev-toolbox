//! La rubrique Données (RG-766) : sauvegarder, restaurer et réinitialiser. Les fenêtres qui suivent un clic
//! sont dans `data_windows.rs`, et le travail dans `background_work.rs`.

use eframe::egui::{Button, Ui};

use super::Request;
use crate::{
    core::i18n::Language,
    system::folder::AppFolder,
    ui::components::{
        buttons::text_button,
        settings::{setting_block, setting_card, setting_row::row},
    },
};

mod background_work;
mod backup_dialog;
mod confirm_dialog;
pub mod data_windows;
mod password_dialog;
mod progress_dialog;

pub fn show(ui: &mut Ui, language: Language, folder: &AppFolder) -> Option<Request> {
    let (texts, settings) = (&language.texts().data, &language.texts().settings);
    let mut request = None;
    setting_block::show(ui, &texts.backup_block, |ui| {
        setting_card::show(ui, |ui| {
            let can_read = folder.root().is_some();
            row(ui, &texts.backup, &texts.backup_help, |ui| {
                let button = Button::new(&texts.backup_button);
                if ui.add_enabled(can_read, button).clicked() {
                    request = Some(Request::BackUp);
                }
            });
            // RG-41 : sans dossier modifiable, rien ne peut être remplacé.
            let can_write = folder.writable_root().is_some();
            row(ui, &texts.restore, &texts.restore_help, |ui| {
                let button = Button::new(&texts.restore_button);
                if ui.add_enabled(can_write, button).clicked() {
                    request = Some(Request::Restore);
                }
            });
        });
    });
    // RG-753 : la confirmation vient ensuite.
    setting_block::show(ui, &settings.reset_block, |ui| {
        row(ui, &settings.reset, &settings.reset_help, |ui| {
            let button = text_button::removal(ui, &*settings.reset_button);
            if ui.add(button).clicked() {
                request = Some(Request::ResetSettings);
            }
        });
    });
    request
}
