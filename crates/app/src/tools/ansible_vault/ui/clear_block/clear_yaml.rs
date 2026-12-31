//! La vue « YAML » de « Clair » : le fichier complet, avec les valeurs en clair (RG-215, RG-227). En
//! lecture seule.

use eframe::egui::{Id, Ui};

use crate::{
    tools::ansible_vault::{
        VaultTool,
        domain::settings::View,
        texts::Texts,
        ui::{actions::Action, vault_colors},
    },
    ui::components::{
        private_copy,
        text_field::{Access, Options},
    },
};

pub(in crate::tools::ansible_vault::ui) fn id() -> Id {
    Id::unique("vault_clear_yaml")
}

impl VaultTool {
    /// À refaire quand une valeur ou la vue change. La liste n'en a pas besoin : rien n'est gardé.
    pub(in crate::tools::ansible_vault::ui) fn write_clear_yaml(&mut self) {
        let list = self.list.as_ref();
        let list = list.filter(|_| self.settings.view == View::Yaml);
        self.clear_yaml
            .set(list.map(|list| list.write_clear()).unwrap_or_default());
    }

    pub(super) fn show_clear_yaml(
        &mut self,
        ui: &mut Ui,
        title: Id,
        texts: &Texts,
        actions: &mut Vec<Action>,
    ) {
        let options = Options {
            access: Access::ReadOnly,
            is_bare: true,
            has_numbers: true,
            colors: vault_colors::CLEAR_YAML,
            ..Options::new(id(), title, &texts.clear_text, texts.fields(), usize::MAX)
        };
        // RG-198
        let (_, copied) = private_copy::catch(ui, |ui| self.clear_yaml.show(ui, &options));
        actions.extend(copied.map(Action::CopySecret));
    }
}
