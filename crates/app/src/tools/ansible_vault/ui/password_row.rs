//! La ligne du mot de passe : son champ, masqué, et le bouton pour l'afficher (RG-195), puis le vault
//! ID.

use eframe::egui::{Id, Ui};
use egui_phosphor::regular as icons;

use super::{actions::Action, encrypted_block::too_long_message};
use crate::{
    tools::ansible_vault::{VaultTool, domain::password, texts::Texts},
    ui::components::{
        icon_button, message, private_copy,
        text_field::{Options, TextField, one_line},
    },
};

const WIDTH: f32 = 320.0;

pub(super) fn id() -> Id {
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
    pub(super) fn show_password_row(
        &mut self,
        ui: &mut Ui,
        texts: &Texts,
        actions: &mut Vec<Action>,
    ) {
        let limit = self.settings.text_limit();
        ui.horizontal(|ui| {
            let title = ui.label(&texts.password).id;
            show_field(
                ui,
                Options::new(id(), title, &texts.password, texts.fields(), limit),
                &mut self.password,
                &mut self.is_password_shown,
                texts,
                actions,
            );
            self.show_vault_id(ui, texts, actions);
        });
        show_messages(ui, &self.password, limit, texts);
        // RG-194
        if !self.shape().is_label_allowed() {
            message::error(ui, &texts.forbidden_label);
        }
    }

    /// RG-218
    pub(super) fn show_copy_warning(&self, ui: &mut Ui, texts: &Texts) {
        if self.is_copy_ordinary {
            message::warning(ui, &texts.ordinary_copy);
        }
    }
}
