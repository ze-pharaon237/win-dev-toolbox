//! Le mot de passe : son champ, masqué, et le bouton pour l'afficher (RG-195), puis le vault ID, s'il y
//! en a un (RG-549).

use eframe::egui::{Id, Label, Ui};
use egui_phosphor::regular as icons;

use super::label_passwords;
use crate::{
    tools::ansible_vault::{
        VaultTool,
        domain::vault::password,
        texts::Texts,
        ui::{actions::Action, encrypted_block::too_long_message},
    },
    ui::components::{
        buttons::icon_button,
        messages::message,
        private_copy,
        text_field::{Options, TextField, one_line},
    },
};

const WIDTH: f32 = 320.0;
/// Avant l'étiquette.
const GAP: f32 = 16.0;

pub(in crate::tools::ansible_vault::ui) fn id() -> Id {
    Id::unique("vault_password")
}

/// Le champ masqué, et son bouton.
pub(super) fn show_field(
    ui: &mut Ui,
    options: Options<'_>,
    password: &mut TextField,
    is_shown: &mut bool,
    texts: &Texts,
    actions: &mut Vec<Action>,
) {
    let mut field = one_line(ui, WIDTH);
    let options = Options {
        is_single_line: true,
        is_masked: !*is_shown,
        ..options
    };
    // RG-217 : affiché, le mot de passe se copie, et c'est un secret aussi.
    let (change, copied) = private_copy::catch(&mut field, |ui| password.show(ui, &options));
    actions.extend(change.map(Action::Followed));
    actions.extend(copied.map(Action::CopySecret));
    let (icon, text) = if *is_shown {
        (icons::EYE_SLASH, &texts.hide_password)
    } else {
        (icons::EYE, &texts.show_password)
    };
    if icon_button::show(ui, icon, text, None, true) {
        *is_shown = !*is_shown;
    }
}

/// RG-195, RG-203
pub(super) fn show_messages(ui: &mut Ui, password: &TextField, limit: usize, texts: &Texts) {
    too_long_message(ui, password, limit, texts);
    if password::has_outer_space(password.text()) {
        message::warning(ui, &texts.outer_space);
    }
}

impl VaultTool {
    /// RG-549 : celle du seul mot de passe affiché, vide s'il n'y en a pas.
    fn single_label(&self) -> &str {
        match &self.label_passwords[..] {
            [row] => &row.name,
            _ => &self.label,
        }
    }

    /// Le mot de passe d'un vault seul, ou celui de toutes les valeurs d'un YAML (RG-511).
    pub(super) fn show_password_row(
        &mut self,
        ui: &mut Ui,
        texts: &Texts,
        actions: &mut Vec<Action>,
    ) {
        let limit = self.settings.text_limit();
        let title = ui.label(&texts.password).id;
        let (id, field, is_shown) = match &mut self.label_passwords[..] {
            [row] => (
                label_passwords::id(&row.name),
                &mut row.field,
                &mut row.is_shown,
            ),
            _ => (id(), &mut self.password, &mut self.is_password_shown),
        };
        let options = Options::new(id, title, &texts.password, texts.fields(), limit);
        show_field(ui, options, field, is_shown, texts, actions);
        let label = self.single_label();
        if !label.is_empty() {
            ui.add_space(GAP);
            // Elle vient du vault : elle peut être très longue.
            ui.add(Label::new(texts.vault_id.replace("{name}", label)).truncate());
        }
    }

    /// Sous la ligne du mot de passe.
    pub(super) fn show_password_messages(&self, ui: &mut Ui, texts: &Texts) {
        let limit = self.settings.text_limit();
        let [row] = &self.label_passwords[..] else {
            show_messages(ui, &self.password, limit, texts);
            return;
        };
        show_messages(ui, &row.field, limit, texts);
        if self.ignores_password(0) {
            message::warning(ui, &texts.ignored_only_password);
        }
    }

    /// RG-218
    pub(in crate::tools::ansible_vault::ui) fn show_copy_warning(
        &self,
        ui: &mut Ui,
        texts: &Texts,
    ) {
        if self.is_copy_ordinary {
            message::warning(ui, &texts.ordinary_copy);
        }
    }
}
