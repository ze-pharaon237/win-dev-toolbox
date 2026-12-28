//! La ligne du mot de passe : son champ, masqué, et le bouton pour l'afficher (RG-195).

use eframe::egui::{Id, Sense, Ui, UiBuilder, vec2};
use egui_phosphor::regular as icons;

use super::{actions::Action, encrypted_block::too_long_message};
use crate::{
    tools::ansible_vault::{
        VaultTool,
        domain::{password, reading::CLEAR_LIMIT},
        texts::Texts,
    },
    ui::components::{
        icon_button, message, private_copy,
        text_field::{Options, line_height},
    },
};

const WIDTH: f32 = 320.0;

pub(super) fn id() -> Id {
    Id::unique("vault_password")
}

impl VaultTool {
    pub(super) fn show_password_row(
        &mut self,
        ui: &mut Ui,
        texts: &Texts,
        actions: &mut Vec<Action>,
    ) {
        ui.horizontal(|ui| {
            let title = ui.label(&texts.password).id;
            let size = vec2(WIDTH, line_height(ui));
            let (area, _) = ui.allocate_exact_size(size, Sense::hover());
            let mut field = ui.new_child(UiBuilder::new().max_rect(area));
            let options = Options {
                is_single_line: true,
                is_masked: !self.is_password_shown,
                ..Options::new(id(), title, &texts.password, texts.fields(), CLEAR_LIMIT)
            };
            // RG-217 : affiché, le mot de passe se copie, et c'est un secret aussi.
            let (change, copied) =
                private_copy::catch(&mut field, |ui| self.password.show(ui, &options));
            actions.extend(change.map(Action::Password));
            actions.extend(copied.map(Action::CopySecret));
            let (icon, text) = if self.is_password_shown {
                (icons::EYE_SLASH, &texts.hide_password)
            } else {
                (icons::EYE, &texts.show_password)
            };
            if icon_button::show(ui, icon, text, None, true) {
                self.is_password_shown = !self.is_password_shown;
            }
        });
        too_long_message(ui, &self.password, CLEAR_LIMIT, texts);
        if password::has_outer_space(self.password.text()) {
            message::warning(ui, &texts.outer_space);
        }
        if self.is_copy_ordinary {
            message::warning(ui, &texts.ordinary_copy);
        }
    }
}
