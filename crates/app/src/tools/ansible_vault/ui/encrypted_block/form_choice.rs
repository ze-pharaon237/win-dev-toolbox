//! « Brut » ou « YAML », après le titre de « Chiffré » (RG-191, RG-720).

use eframe::egui::Ui;

use crate::{
    tools::ansible_vault::{VaultTool, domain::vault::shape::Form, texts::Texts},
    ui::components::grouped_choice,
};

/// Rend l'autre forme si je la choisis.
pub(super) fn show(ui: &mut Ui, form: Form, is_enabled: bool, texts: &Texts) -> Option<Form> {
    let choices = [
        (Form::File, texts.file.as_str()),
        (Form::YamlValue, texts.yaml_value.as_str()),
    ];
    grouped_choice::show(ui, form, &choices, is_enabled)
}

impl VaultTool {
    /// Les valeurs d'un YAML ont toutes la même forme.
    pub(super) fn shown_form(&self) -> Form {
        if self.list.is_some() {
            Form::YamlValue
        } else {
            self.form
        }
    }

    /// Avec plusieurs valeurs, ou sans vault lisible, il n'y a rien à présenter autrement.
    pub(super) fn can_switch_form(&self) -> bool {
        self.list.is_none() && !self.has_unreadable_vault()
    }
}
