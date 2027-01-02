//! Avant de chiffrer une note : les risques, et le choix entre les deux modes (RG-522, RG-539).

use eframe::egui::Ui;

use super::identity_check::AfterCheck;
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

#[derive(Clone, Copy)]
enum End {
    EncryptFile,
    /// RG-758 : la méthode se choisit dans la fenêtre suivante.
    ChooseMethod,
    Cancel,
}

impl NotepadTool {
    pub(in crate::tools::notepad::ui) fn show_encryption_question(
        &mut self,
        ui: &Ui,
        id: NoteId,
        texts: &Texts,
    ) {
        let Some(list) = &self.list else { return };
        let text = texts.encrypt_text(list.name(id));
        // « Annuler » est le choix par défaut, à droite.
        let buttons = [
            (End::Cancel, &*texts.common().cancel, None),
            (End::ChooseMethod, &*texts.encrypt_with_windows, None),
            (End::EncryptFile, &*texts.encrypt_file, None),
        ];
        let title = &texts.encrypt_title;
        let answer = dialog::show_choices(ui.ctx(), title, WIDTH, buttons, End::Cancel, |ui| {
            ui.label(text);
            ui.add_space(GAP);
            message::warning(ui, &texts.encrypt_loss);
            for (name, help) in [
                (&texts.encrypt_file, &texts.encrypt_file_help),
                (
                    &texts.encrypt_with_windows,
                    &texts.encrypt_with_windows_help,
                ),
            ] {
                ui.add_space(GAP);
                ui.strong(format!("{name} :"));
                ui.label(help);
            }
        });
        let Some(end) = answer else { return };
        self.confirmation = None;
        match end {
            End::ChooseMethod => self.choose_method(ui.ctx(), id),
            End::Cancel => self.focus_note(),
            End::EncryptFile => {
                self.focus_note();
                let then = AfterCheck::Protect(Protection::Encrypted);
                self.with_identity(ui.ctx(), id, then, texts);
            }
        }
    }
}
