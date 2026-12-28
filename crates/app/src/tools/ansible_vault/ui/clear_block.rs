//! Le bloc « Clair » : le texte déchiffré, en lecture seule.

use eframe::egui::{Id, Rect, Ui};

use super::actions::Action;
use crate::{
    tools::ansible_vault::{
        VaultTool,
        domain::reading::{CLEAR_LIMIT, Reading},
        texts::Texts,
    },
    ui::components::{
        block, block_buttons, message, private_copy,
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
        let mut copies = false;
        // Un ancien texte, affiché pendant un calcul, ne se copie pas.
        let can_copy = self.is_up_to_date() && !self.clear.text().is_empty();
        block::show(
            ui,
            area,
            &texts.clear_text,
            |_ui| {},
            |ui| {
                copies =
                    block_buttons::copy_button(ui, texts.fields(), &texts.clear_text, can_copy);
            },
            |ui, title| {
                // RG-179
                if let Reading::Binary(size) = self.report.reading {
                    let size = texts.fields().size(size);
                    message::info(ui, &texts.binary.replace("{size}", &size));
                }
                let options = Options {
                    access: Access::ReadOnly,
                    has_numbers: true,
                    ..Options::new(id(), title, &texts.clear_text, texts.fields(), CLEAR_LIMIT)
                };
                // RG-198 : le menu du clic droit copie aussi.
                let (_, copied) = private_copy::catch(ui, |ui| self.clear.show(ui, &options));
                actions.extend(copied.map(Action::CopySecret));
            },
        );
        if copies {
            actions.push(Action::CopySecret(self.clear.text().to_owned()));
        }
    }
}
