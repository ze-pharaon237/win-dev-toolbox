//! Sous le titre de « Chiffré » : le nom de la valeur, séparé du vault par un trait (RG-192, RG-548).

use eframe::egui::{Id, Ui};

use crate::{
    tools::ansible_vault::{
        VaultTool, domain::vault::reading::SHORT_TEXT_LIMIT, texts::Texts, ui::actions::Action,
    },
    ui::components::{
        block,
        text_field::{Options, one_line},
    },
};

pub(in crate::tools::ansible_vault::ui) fn id() -> Id {
    Id::unique("vault_name")
}

impl VaultTool {
    pub(super) fn show_name_row(&mut self, ui: &mut Ui, texts: &Texts, actions: &mut Vec<Action>) {
        // Sans vault lisible, il n'y a rien à nommer.
        let is_enabled = !self.has_unreadable_vault();
        ui.add_enabled_ui(is_enabled, |ui| {
            ui.horizontal(|ui| {
                let title = ui.label(&texts.value_name).id;
                let options = Options {
                    is_single_line: true,
                    ..Options::new(
                        id(),
                        title,
                        &texts.value_name,
                        texts.fields(),
                        SHORT_TEXT_LIMIT,
                    )
                };
                let width = ui.available_width();
                let mut place = one_line(ui, width);
                let change = self.name.show(&mut place, &options);
                actions.extend(change.map(Action::Followed));
            });
        });
        block::separator(ui);
    }
}
