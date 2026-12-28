//! Ce que je peux faire dans la page, et ce que cela change.

use eframe::egui::Ui;

use super::{clear_block, encrypted_block, password_row};
use crate::{
    core::logger::TaskEnd,
    tools::ansible_vault::{VaultTool, domain::reading::Report, ui::calculation::Interruption},
    ui::components::text_field::Change,
};

pub enum Action {
    Encrypted(Change),
    Password(Change),
    /// Le vault n'est pas un secret : sa copie est ordinaire.
    CopyEncrypted,
    /// RG-198 : une copie faite dans un champ secret.
    CopySecret(String),
    Cancel,
    Retry,
    Erase,
}

impl VaultTool {
    pub(in crate::tools::ansible_vault) fn act(&mut self, ui: &Ui, action: Action) {
        match action {
            Action::Encrypted(change) | Action::Password(change) => self.follow_typing(ui, change),
            Action::CopyEncrypted => ui.copy_text(self.encrypted.text().to_owned()),
            Action::CopySecret(text) => self.copy_secret(ui, text),
            Action::Cancel => {
                let elapsed = self.worker.waiting_for().unwrap_or_default();
                self.worker.cancel();
                self.log(TaskEnd::Cancelled, elapsed);
                self.interruption = Some(Interruption::Cancelled);
            }
            Action::Retry => self.submit(ui),
            Action::Erase => self.erase(ui),
        }
    }

    /// RG-200 : tout, mot de passe et historique d'annulation compris.
    fn erase(&mut self, ui: &Ui) {
        self.worker.cancel();
        self.encrypted.erase(ui.ctx(), encrypted_block::id());
        self.password.erase(ui.ctx(), password_row::id());
        self.clear.erase(ui.ctx(), clear_block::id());
        self.is_password_shown = false;
        self.report = Report::default();
        self.due = None;
        self.interruption = None;
        self.is_abandoned = false;
        self.is_copy_ordinary = false;
    }
}
