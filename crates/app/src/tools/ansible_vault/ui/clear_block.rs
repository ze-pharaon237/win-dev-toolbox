//! Le bloc « Clair » : le texte déchiffré, ou celui à chiffrer (F-39, F-40).

use eframe::egui::{Id, Rect, Ui};

use super::{
    actions::Action,
    encrypted_block::{MEMORY_PER_BYTE, too_long_message},
};
use crate::{
    tools::ansible_vault::{
        VaultTool,
        domain::{clear_text::with_crlf, linked::State, reading::CLEAR_LIMIT, shape::Form},
        texts::Texts,
    },
    ui::components::{
        block,
        block_buttons::{Clicks, lock_button},
        field_messages::{bottom_messages, large_warning},
        message, private_copy,
        text_field::{Access, Options},
    },
};

pub fn id() -> Id {
    Id::unique("vault_clear")
}

impl VaultTool {
    pub(super) fn show_clear(
        &mut self,
        ui: &mut Ui,
        area: Rect,
        texts: &Texts,
        actions: &mut Vec<Action>,
    ) {
        let mut clicks = Clicks::default();
        let mut toggles = false;
        // RG-221
        let can_copy = self.is_up_to_date() && !self.clear.text().is_empty();
        let can_edit = self.can_edit_clear();
        let is_locked = !can_edit || self.clear.is_locked();
        block::show(
            ui,
            area,
            &texts.clear_text,
            |ui| toggles = lock_button(ui, texts.fields(), &texts.clear_text, is_locked, can_edit),
            |ui| clicks.show(ui, texts.fields(), &texts.clear_text, can_copy, can_edit),
            |ui, title| {
                bottom_messages(ui, self.has_clear_messages(), |ui| {
                    self.clear_messages(ui, texts, actions);
                });
                large_warning(ui, &self.clear, MEMORY_PER_BYTE, texts.fields());
                let options = Options {
                    access: if can_edit {
                        Access::Editable
                    } else {
                        Access::ReadOnly
                    },
                    has_numbers: true,
                    ..Options::new(id(), title, &texts.clear_text, texts.fields(), CLEAR_LIMIT)
                };
                // RG-198 : le menu du clic droit copie aussi.
                let (change, copied) = private_copy::catch(ui, |ui| self.clear.show(ui, &options));
                actions.extend(change.map(Action::Followed));
                let copied = copied.map(|text| self.with_line_ends(text));
                actions.extend(copied.map(Action::CopySecret));
            },
        );
        if toggles {
            self.clear.toggle_lock();
        }
        if clicks.apply(ui, &mut self.clear, id()) {
            let text = self.with_line_ends(self.clear.text().to_owned());
            actions.push(Action::CopySecret(text));
        }
    }

    /// RG-188 : ce qui est copié a les fins de ligne du vault, que le champ ne garde pas.
    fn with_line_ends(&self, text: String) -> String {
        if self.is_crlf { with_crlf(&text) } else { text }
    }

    /// RG-190
    fn holds_a_vault(&self) -> bool {
        self.is_up_to_date() && self.state == State::AlreadyAVault
    }

    /// RG-189
    fn has_final_line_break(&self) -> bool {
        self.form == Form::YamlValue && self.clear.text().ends_with('\n')
    }

    fn has_clear_messages(&self) -> bool {
        self.clear.too_long
            || self.is_crlf
            || self.binary_size().is_some()
            || self.holds_a_vault()
            || self.has_final_line_break()
    }

    fn clear_messages(&self, ui: &mut Ui, texts: &Texts, actions: &mut Vec<Action>) {
        too_long_message(ui, &self.clear, CLEAR_LIMIT, texts);
        if self.holds_a_vault() {
            message::warning(ui, &texts.already_a_vault);
            if ui.button(&texts.move_to_encrypted).clicked() {
                actions.push(Action::MoveToEncrypted);
            }
        } else if self.has_final_line_break() {
            message::warning(ui, &texts.final_line_break);
        }
        if self.is_crlf {
            message::info(ui, &texts.crlf);
        }
        // RG-179
        if let Some(size) = self.binary_size() {
            let size = texts.fields().size(size);
            message::info(ui, &texts.binary.replace("{size}", &size));
        }
    }
}
