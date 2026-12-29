//! Ce que je peux faire dans la page, et ce que cela change.

use std::sync::Arc;

use eframe::egui::Ui;

use super::{
    calculation::Interruption, clear_block, encrypted_block, form_rows, password_row,
    vault_id_field,
};
use crate::{
    core::logger::TaskEnd,
    tools::ansible_vault::{
        VaultTool,
        domain::{
            linked::{Known, Secret, State},
            password,
            shape::Form,
        },
    },
    ui::components::text_field::Change,
};

pub enum Action {
    Encrypted(Change),
    /// Le texte clair, le mot de passe, l'étiquette ou le nom : « Chiffré » suit.
    Followed(Change),
    /// RG-191
    Form(Form),
    /// Le vault n'est pas un secret : sa copie est ordinaire.
    CopyEncrypted,
    /// RG-198 : une copie faite dans un champ secret.
    CopySecret(String),
    /// RG-190
    MoveToEncrypted,
    Cancel,
    Retry,
    Erase,
}

impl VaultTool {
    pub(in crate::tools::ansible_vault) fn act(&mut self, ui: &Ui, action: Action) {
        match action {
            Action::Encrypted(change) => {
                self.must_read = true;
                self.follow_typing(ui, change);
            }
            Action::Followed(change) => self.follow_typing(ui, change),
            Action::Form(form) => {
                self.form = form;
                self.submit(ui);
            }
            Action::CopyEncrypted => {
                if self.must_read || !self.is_waiting() {
                    self.copy_encrypted(ui);
                    return;
                }
                // RG-183 : tout de suite. Un calcul déjà lancé finira de lui-même.
                if self.due.is_some() {
                    self.submit(ui);
                }
                self.copies_when_ready = true;
            }
            Action::CopySecret(text) => self.copy_secret(ui, text),
            Action::MoveToEncrypted => {
                self.encrypted.set(self.clear.text().to_owned());
                self.encrypted.set_lock(None);
                self.clear.erase(ui.ctx(), clear_block::id());
                self.must_read = true;
                self.submit(ui);
            }
            Action::Cancel => {
                let elapsed = self.worker.waiting_for().unwrap_or_default();
                self.worker.cancel();
                self.log(TaskEnd::Cancelled, elapsed);
                self.interrupt(Interruption::Cancelled);
            }
            Action::Retry => self.submit(ui),
            Action::Erase => self.erase(ui),
        }
    }

    /// Le vault affiché est-il à copier, maintenant ou à la fin du calcul ?
    pub(super) fn can_copy_encrypted(&self) -> bool {
        // RG-216 : ce que j'ai mis dans « Chiffré » se reprend toujours.
        if self.must_read {
            return !self.encrypted.is_blank();
        }
        let original = self.known.original.as_deref();
        if self.interruption.is_some() || !self.shape().is_allowed(original) {
            return false;
        }
        // RG-185, RG-186
        let has_password = !password::clean(self.password.text()).is_empty();
        let has_content = original.is_some() || !self.clear.text().is_empty();
        if !self.known.is_closed() && !(has_password && has_content) {
            return false;
        }
        self.is_waiting() || (self.state != State::AlreadyAVault && !self.encrypted.is_blank())
    }

    pub(super) fn copy_encrypted(&mut self, ui: &Ui) {
        if self.can_copy_encrypted() {
            ui.copy_text(self.encrypted.text().to_owned());
            self.mark_as_copied();
        }
    }

    /// RG-199
    pub(super) fn mark_as_copied(&mut self) {
        if self.must_read {
            return;
        }
        let Known { opened, made, .. } = &self.known;
        let secret = match self.state {
            State::Opened => opened.as_ref(),
            State::Encrypted | State::NewPassword => made.as_ref().map(|made| &made.secret),
            _ => None,
        };
        if let Some(secret) = secret {
            self.saved = Some(Arc::clone(secret));
        }
    }

    /// RG-199 : le texte clair ou le mot de passe n'est plus celui du vault lu ou copié.
    pub(in crate::tools::ansible_vault) fn has_uncopied_change(&self) -> bool {
        let is_new = self.known.original.is_none();
        if self.must_read || self.known.is_closed() || (is_new && self.clear.text().is_empty()) {
            return false;
        }
        let Some(saved) = self.saved.as_deref() else {
            return true;
        };
        let Secret { content, password } = saved;
        // Un contenu qui n'est pas du texte ne peut pas changer (RG-179).
        let has_same_content = self.binary_size().is_some()
            || content.as_bytes() == self.clear_text().into_content().as_bytes();
        !has_same_content || password != password::clean(self.password.text())
    }

    /// RG-200 : tout, mot de passe et historique d'annulation compris.
    fn erase(&mut self, ui: &Ui) {
        self.worker.cancel();
        for (field, id) in [
            (&mut self.encrypted, encrypted_block::id()),
            (&mut self.password, password_row::id()),
            (&mut self.clear, clear_block::id()),
            (&mut self.label, vault_id_field::id()),
            (&mut self.name, form_rows::name_id()),
        ] {
            field.erase(ui.ctx(), id);
        }
        self.is_password_shown = false;
        self.form = Form::default();
        self.is_crlf = false;
        self.state = State::default();
        self.known = Known::default();
        self.must_read = false;
        self.copies_when_ready = false;
        self.saved = None;
        self.due = None;
        self.interruption = None;
        self.is_abandoned = false;
        self.is_copy_ordinary = false;
    }
}
