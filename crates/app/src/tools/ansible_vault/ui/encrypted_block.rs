//! Le bloc « Chiffré » : le vault, et pourquoi il n'est pas lu (RG-203, RG-216).

use eframe::egui::{Id, Rect, Ui};

use super::{actions::Action, calculation::Interruption};
use crate::{
    tools::ansible_vault::{
        VaultTool,
        domain::reading::{ENCRYPTED_LIMIT, Reading},
        texts::Texts,
    },
    ui::components::{
        block,
        block_buttons::{Clicks, lock_button},
        field_messages::{bottom_messages, large_warning},
        message,
        text_field::{Options, TextField},
    },
};

/// RG-125 : RAM prise par un gros texte modifiable. Un vault a des lignes courtes, comme un JSON mis en
/// forme : c'est la mesure faite pour le JWT.
const MEMORY_PER_BYTE: usize = 260;

pub(super) fn id() -> Id {
    Id::unique("vault_encrypted")
}

/// RG-203
pub(super) fn too_long_message(ui: &mut Ui, field: &TextField, limit: usize, texts: &Texts) {
    if field.too_long {
        let limit = texts.fields().size(limit);
        message::error(ui, &texts.too_long.replace("{limit}", &limit));
    }
}

impl VaultTool {
    pub(super) fn show_encrypted(
        &mut self,
        ui: &mut Ui,
        area: Rect,
        texts: &Texts,
        actions: &mut Vec<Action>,
    ) {
        let mut clicks = Clicks::default();
        let mut toggles = false;
        let can_copy = !self.encrypted.is_blank();
        let is_locked = self.encrypted.is_locked();
        block::show(
            ui,
            area,
            &texts.encrypted,
            |ui| toggles = lock_button(ui, texts.fields(), &texts.encrypted, is_locked, true),
            |ui| clicks.copy_and_paste(ui, texts.fields(), &texts.encrypted, can_copy),
            |ui, title| {
                bottom_messages(ui, self.has_messages(), |ui| {
                    self.encrypted_messages(ui, texts, actions);
                });
                large_warning(ui, &self.encrypted, MEMORY_PER_BYTE, texts.fields());
                let options = Options::new(
                    id(),
                    title,
                    &texts.encrypted,
                    texts.fields(),
                    ENCRYPTED_LIMIT,
                );
                let change = self.encrypted.show(ui, &options);
                actions.extend(change.map(Action::Encrypted));
            },
        );
        if toggles {
            self.encrypted.toggle_lock();
        }
        if clicks.apply(ui, &mut self.encrypted, id()) {
            actions.push(Action::CopyEncrypted);
        }
    }

    fn has_messages(&self) -> bool {
        self.is_slow()
            || self.interruption.is_some()
            || self.encrypted.too_long
            || self.report.is_folded
            || matches!(self.report.reading, Reading::Failed(_))
    }

    fn encrypted_messages(&self, ui: &mut Ui, texts: &Texts, actions: &mut Vec<Action>) {
        // RG-146
        if self.is_slow() {
            ui.horizontal(|ui| {
                ui.label(&texts.computing);
                if ui.button(&texts.cancel).clicked() {
                    actions.push(Action::Cancel);
                }
            });
        }
        if let Some(interruption) = self.interruption {
            match interruption {
                Interruption::Cancelled => message::warning(ui, &texts.cancelled),
                Interruption::Crashed => message::error(ui, &texts.crashed),
            }
            if ui.button(&texts.retry).clicked() {
                actions.push(Action::Retry);
            }
        }
        too_long_message(ui, &self.encrypted, ENCRYPTED_LIMIT, texts);
        if self.is_up_to_date()
            && let Reading::Failed(problem) = &self.report.reading
        {
            message::error(ui, &texts.problem(problem));
        }
        if self.report.is_folded {
            message::warning(ui, &texts.folded);
        }
    }
}
