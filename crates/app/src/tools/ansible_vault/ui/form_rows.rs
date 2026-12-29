//! Sous le titre de « Chiffré » : « Vault brut » ou « Valeur YAML », puis le nom de la valeur (RG-191,
//! RG-192).

use eframe::egui::{Id, Ui};

use super::actions::Action;
use crate::{
    tools::ansible_vault::{
        VaultTool,
        domain::{reading::SHORT_TEXT_LIMIT, shape::Form},
        texts::Texts,
    },
    ui::components::text_field::{Options, one_line},
};

pub(super) fn name_id() -> Id {
    Id::unique("vault_name")
}

impl VaultTool {
    pub(super) fn show_form_rows(&mut self, ui: &mut Ui, texts: &Texts, actions: &mut Vec<Action>) {
        // Sans vault lisible, il n'y a rien à présenter autrement.
        let is_enabled = !self.has_unreadable_vault();
        ui.add_enabled_ui(is_enabled, |ui| {
            ui.horizontal(|ui| {
                for (form, text) in [
                    (Form::File, &texts.file),
                    (Form::YamlValue, &texts.yaml_value),
                ] {
                    let is_current = self.form == form;
                    if ui.selectable_label(is_current, text).clicked() && !is_current {
                        actions.push(Action::Form(form));
                    }
                }
            });
            if self.form == Form::File {
                return;
            }
            ui.horizontal(|ui| {
                let title = ui.label(&texts.value_name).id;
                let options = Options {
                    is_single_line: true,
                    ..Options::new(
                        name_id(),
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
    }
}
