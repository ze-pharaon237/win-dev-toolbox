//! Avant de chiffrer une note : les risques, et le choix entre les deux modes (RG-522, RG-539).

use eframe::egui::Ui;

use super::pin_request::AfterPin;
use crate::{
    tools::notepad::{
        NotepadTool,
        domain::notes::{note_index::NoteId, protection::Protection},
        texts::Texts,
    },
    ui::components::{dialogs::dialog, messages::message},
};

const GAP: f32 = 8.0;
/// Les trois boutons tiennent sur une ligne, dans les deux langues.
const WIDTH: f32 = 520.0;

impl NotepadTool {
    /// `is_encrypted` : elle l'est déjà, il ne reste que le PIN à ajouter.
    pub(in crate::tools::notepad::ui) fn show_encryption_question(
        &mut self,
        ui: &Ui,
        id: NoteId,
        is_encrypted: bool,
        texts: &Texts,
    ) {
        let Some(list) = &self.list else { return };
        let text = texts.encrypt_text(list.name(id));
        // RG-529
        let pin_problem = (!self.encryption.has_pin).then_some(texts.pin_needs_windows_11.as_str());
        // « Annuler » est le choix par défaut, à droite.
        let cancel = (None, texts.common().cancel.as_str(), None);
        let with_pin = (
            Some(Protection::Pin),
            texts.encrypt_with_pin.as_str(),
            pin_problem,
        );
        let answer = if is_encrypted {
            let title = &texts.encrypt_with_pin_title;
            let buttons = [cancel, with_pin];
            dialog::show_choices(ui.ctx(), title, WIDTH, buttons, None, |ui| {
                ui.label(text);
                ui.add_space(GAP);
                message::warning(ui, &texts.encrypt_loss);
                ui.add_space(GAP);
                ui.label(&texts.encrypt_with_pin_help);
            })
        } else {
            let title = &texts.encrypt_title;
            let without_pin = (
                Some(Protection::Encrypted),
                texts.encrypt_file.as_str(),
                None,
            );
            let buttons = [cancel, with_pin, without_pin];
            dialog::show_choices(ui.ctx(), title, WIDTH, buttons, None, |ui| {
                ui.label(text);
                ui.add_space(GAP);
                message::warning(ui, &texts.encrypt_loss);
                for (name, help) in [
                    (&texts.encrypt_file, &texts.encrypt_file_help),
                    (&texts.encrypt_with_pin, &texts.encrypt_with_pin_help),
                ] {
                    ui.add_space(GAP);
                    ui.strong(format!("{name} :"));
                    ui.label(help);
                }
            })
        };
        let Some(chosen) = answer else { return };
        self.confirmation = None;
        self.focus_note();
        if let Some(protection) = chosen {
            self.with_pin(ui.ctx(), id, AfterPin::Protect(protection), texts);
        }
    }
}
