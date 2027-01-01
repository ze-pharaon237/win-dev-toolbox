//! Le bouton de « Chiffré » qui passe de « Vault brut » à « Valeur YAML », et inversement (RG-191,
//! RG-547).

use eframe::egui::{Button, Ui, WidgetInfo, accesskit::Role};
use egui_phosphor::regular as icons;

use crate::tools::ansible_vault::{VaultTool, domain::vault::shape::Form, texts::Texts};

/// Montre la forme actuelle. Rend l'autre si je clique.
pub(super) fn show(ui: &mut Ui, form: Form, is_enabled: bool, texts: &Texts) -> Option<Form> {
    let (text, other, other_text) = match form {
        Form::File => (&texts.file, Form::YamlValue, &texts.yaml_value),
        Form::YamlValue => (&texts.yaml_value, Form::File, &texts.file),
    };
    let action = texts.switch_form.replace("{form}", other_text);
    let button = Button::new(format!("{} {text}", icons::ARROWS_LEFT_RIGHT)).small();
    let response = ui.add_enabled(is_enabled, button);
    // La forme actuelle, puis ce que fait le bouton : un lecteur d'écran n'a pas l'info-bulle.
    let name = format!("{text}. {action}");
    response.widget_info(|| WidgetInfo::labeled(Role::Button, is_enabled, &name));
    response.on_hover_text(action).clicked().then_some(other)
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
