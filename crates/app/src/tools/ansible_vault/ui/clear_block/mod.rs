//! Le bloc « Clair » : le texte déchiffré, ou celui à chiffrer (F-39, F-40). Avec un YAML, le même
//! champ montre la valeur ouverte sous la liste (RG-226).

use eframe::egui::{Id, Rect, Ui};

use super::{
    actions::Action,
    encrypted_block::{MEMORY_PER_BYTE, too_long_message},
    vault_colors,
};
use crate::{
    tools::ansible_vault::{
        VaultTool,
        domain::{
            clear_text::{Structure, with_crlf},
            linked::State,
            vault::{reading::Problem, shape::Form},
        },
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
        text_field::{Access, Colors, Options},
    },
};

pub mod clear_yaml;
pub mod value_list;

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
        if self.list.is_some() {
            self.show_values(ui, area, texts, actions);
        } else {
            self.show_clear_field(ui, area, &texts.clear_text, texts, actions);
        }
    }

    pub(super) fn show_clear_field(
        &mut self,
        ui: &mut Ui,
        area: Rect,
        name: &str,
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
            name,
            |ui| {
                toggles = lock_button(ui, texts.fields(), name, is_locked, can_edit);
                clicks.show(ui, texts.fields(), name, can_copy, can_edit);
            },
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
                    is_bare: true,
                    has_numbers: true,
                    colors: self.clear_colors(),
                    ..Options::new(
                        id(),
                        title,
                        name,
                        texts.fields(),
                        self.settings.text_limit(),
                    )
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

    /// RG-542, RG-546
    fn clear_colors(&self) -> Colors<'static> {
        if self.list.is_some() {
            return vault_colors::CLEAR_VALUE;
        }
        match Structure::of(self.clear.text()) {
            Structure::None => Colors::None,
            Structure::Yaml => vault_colors::CLEAR_YAML,
            Structure::Json => vault_colors::CLEAR_JSON,
        }
    }

    /// RG-188 : ce qui est copié a les fins de ligne du vault, que le champ ne garde pas.
    fn with_line_ends(&self, text: String) -> String {
        if self.is_crlf { with_crlf(&text) } else { text }
    }

    /// RG-206 : pourquoi la valeur ouverte sous la liste n'est pas déchiffrée.
    fn selected_problem(&self) -> Option<&Problem> {
        self.list.as_ref()?.problem(self.selected?)
    }

    /// RG-190
    fn holds_a_vault(&self) -> bool {
        if let Some((list, index)) = self.list.as_ref().zip(self.selected) {
            return list.holds_a_vault(index);
        }
        self.is_up_to_date() && self.state == State::AlreadyAVault
    }

    /// RG-189
    fn has_final_line_break(&self) -> bool {
        (self.list.is_some() || self.form == Form::YamlValue) && self.clear.text().ends_with('\n')
    }

    fn has_clear_messages(&self) -> bool {
        self.clear.too_long
            || self.is_crlf
            || self.binary_size().is_some()
            || self.selected_problem().is_some()
            || self.holds_a_vault()
            || self.has_final_line_break()
    }

    fn clear_messages(&self, ui: &mut Ui, texts: &Texts, actions: &mut Vec<Action>) {
        too_long_message(ui, &self.clear, self.settings.text_limit(), texts);
        if let Some(problem) = self.selected_problem() {
            message::error(ui, &texts.problem(problem));
        }
        if self.holds_a_vault() && self.list.is_some() {
            message::warning(ui, &texts.value_already_a_vault);
        } else if self.holds_a_vault() {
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
