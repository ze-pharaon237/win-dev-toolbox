//! Le bloc « Chiffré » : le vault, et pourquoi il n'est pas lu (RG-203, RG-216). Il suit le
//! texte clair et le mot de passe (F-39, F-40, F-44).

use eframe::egui::{Id, Rect, Ui};

use super::{actions::Action, calculation::Interruption, vault_colors};
use crate::{
    tools::ansible_vault::{
        VaultTool,
        domain::{linked::State, vault::shape::Form, yaml::value_list::List},
        texts::Texts,
    },
    ui::components::{
        block,
        buttons::block_buttons::{Clicks, lock_button},
        messages::{
            field_messages::{bottom_messages, large_warning},
            message,
        },
        private_copy,
        text_field::{Options, TextField},
    },
};

pub mod form_button;
pub mod name_row;

/// RG-125 : RAM prise par un gros texte modifiable. Un vault a des lignes courtes, comme un JSON mis en
/// forme : c'est la mesure faite pour le JWT.
pub(super) const MEMORY_PER_BYTE: usize = 260;

/// Un message ne cite pas plus de lignes.
const SHOWN_LINES: usize = 5;

pub(super) fn id() -> Id {
    Id::unique("vault_encrypted")
}

/// RG-203
pub(super) fn too_long_message(ui: &mut Ui, field: &TextField, limit: usize, texts: &Texts) {
    if field.too_long {
        let limit = texts.fields().size(limit);
        message::error(ui, &texts.common().too_long.replace("{limit}", &limit));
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
        let mut new_form = None;
        let (form, can_switch) = (self.shown_form(), self.can_switch_form());
        let can_copy = self.can_copy_encrypted();
        let is_locked = self.encrypted.is_locked();
        block::show(
            ui,
            area,
            &texts.encrypted,
            |ui| {
                toggles = lock_button(ui, texts.fields(), &texts.encrypted, is_locked, true);
                clicks.copy_and_paste(ui, texts.fields(), &texts.encrypted, can_copy);
                new_form = form_button::show(ui, form, can_switch, texts);
            },
            |ui, title| {
                // RG-228
                if self.list.is_none() && self.form == Form::YamlValue {
                    self.show_name_row(ui, texts, actions);
                }
                bottom_messages(ui, self.has_messages(), |ui| {
                    self.encrypted_messages(ui, texts, actions);
                });
                large_warning(ui, &self.encrypted, MEMORY_PER_BYTE, texts.fields());
                let limit = self.settings.encrypted_limit();
                let options = Options {
                    is_bare: true,
                    has_numbers: true,
                    keeps_lines: true,
                    colors: vault_colors::ENCRYPTED,
                    ..Options::new(id(), title, &texts.encrypted, texts.fields(), limit)
                };
                let size = self.encrypted.text().len();
                let (change, copied) =
                    private_copy::catch(ui, |ui| self.encrypted.show(ui, &options));
                // RG-186 : un vault qui n'est plus le bon ne se copie d'aucune façon.
                if let Some(copied) = copied.filter(|_| can_copy) {
                    if copied.len() == size && change.is_none() {
                        actions.push(Action::CopyEncrypted);
                    } else {
                        ui.copy_text(copied);
                    }
                }
                actions.extend(change.map(Action::Encrypted));
            },
        );
        actions.extend(new_form.map(Action::Form));
        if toggles {
            self.encrypted.toggle_lock();
        }
        if clicks.apply(ui, &mut self.encrypted, id()) {
            actions.push(Action::CopyEncrypted);
        }
    }

    /// RG-182 : dans une liste, les lignes à corriger.
    fn folded_lines(&self) -> Vec<usize> {
        let list = self.list.as_ref();
        list.map(List::folded_lines).unwrap_or_default()
    }

    fn has_messages(&self) -> bool {
        self.is_slow()
            || self.interruption.is_some()
            || self.encrypted.too_long
            || self.known.is_folded
            || !self.folded_lines().is_empty()
            || matches!(self.state, State::Failed(_))
            || !self.shape().is_allowed(self.known.original.as_deref())
    }

    fn encrypted_messages(&self, ui: &mut Ui, texts: &Texts, actions: &mut Vec<Action>) {
        // RG-146
        if self.is_slow() {
            ui.horizontal(|ui| {
                ui.label(&texts.common().computing);
                // RG-205
                if let Some((done, total)) = self.progress.get() {
                    let text = texts.progress.replace("{done}", &done.to_string());
                    ui.label(text.replace("{total}", &total.to_string()));
                }
                if ui.button(&texts.common().cancel).clicked() {
                    actions.push(Action::Cancel);
                }
            });
        }
        if let Some(interruption) = self.interruption {
            match interruption {
                Interruption::Cancelled => message::warning(ui, &texts.cancelled),
                Interruption::Crashed => message::error(ui, &texts.common().crashed),
            }
            if ui.button(&texts.retry).clicked() {
                actions.push(Action::Retry);
            }
        }
        too_long_message(ui, &self.encrypted, self.settings.encrypted_limit(), texts);
        if self.is_up_to_date()
            && let State::Failed(problem) = &self.state
        {
            message::error(ui, &texts.problem(problem));
        }
        // RG-192, RG-224
        if !self.shape().is_name_allowed(self.known.original.as_deref()) {
            message::error(ui, &texts.forbidden_name);
        }
        // RG-194, RG-549
        if !self.shape().is_label_allowed() {
            message::error(ui, &texts.forbidden_label);
        }
        if self.known.is_folded {
            message::warning(ui, &texts.folded);
        }
        let lines = self.folded_lines();
        if !lines.is_empty() {
            let more = if lines.len() > SHOWN_LINES { "…" } else { "" };
            let lines = lines.iter().take(SHOWN_LINES).map(usize::to_string);
            let lines = lines.collect::<Vec<_>>().join(", ") + more;
            message::warning(ui, &texts.folded_values.replace("{lines}", &lines));
        }
    }
}
