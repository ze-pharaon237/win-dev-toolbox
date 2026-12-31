//! Les mots de passe des valeurs d'un YAML : une ligne par étiquette de vault ID (RG-209, RG-228).

use eframe::egui::{Align, Id, Label, Layout, ScrollArea, Ui, vec2};

use super::password_row;
use crate::{
    tools::ansible_vault::{VaultTool, texts::Texts, ui::actions::Action},
    ui::components::{
        messages::message,
        text_field::{Options, TextField, line_height},
    },
};

const NAME_WIDTH: f32 = 180.0;
/// Au-delà, les lignes défilent : les blocs gardent leur place.
const MAX_ROWS: f32 = 3.5;

/// Le champ d'une étiquette.
#[derive(Default)]
pub struct LabelPassword {
    /// Celui de l'étiquette, vide s'il n'y en a pas.
    pub name: String,
    pub count: usize,
    pub field: TextField,
    /// RG-195
    pub is_shown: bool,
}

pub(in crate::tools::ansible_vault::ui) fn id(name: &str) -> Id {
    Id::unique("vault_label_password").with(name)
}

impl VaultTool {
    /// Dans l'ordre des étiquettes de la liste.
    pub(in crate::tools::ansible_vault::ui) fn typed_passwords(&self) -> Vec<String> {
        let fields = self.label_passwords.iter();
        fields.map(|row| row.field.text().to_owned()).collect()
    }

    /// RG-214
    pub(super) fn ignores_password(&self, index: usize) -> bool {
        self.is_up_to_date()
            && self.list.as_ref().is_some_and(|list| {
                let typed = self.label_passwords[index].field.text();
                list.ignores(index, typed)
            })
    }

    pub(super) fn show_label_passwords(
        &mut self,
        ui: &mut Ui,
        texts: &Texts,
        actions: &mut Vec<Action>,
    ) {
        let height = line_height(ui) + ui.spacing().item_spacing.y;
        ScrollArea::vertical()
            .id_salt("label_passwords")
            .auto_shrink([false, true])
            .min_scrolled_height(0.0)
            .max_height(MAX_ROWS * height)
            .show(ui, |ui| {
                for index in 0..self.label_passwords.len() {
                    // Sans cela, egui confondrait les champs de deux lignes.
                    ui.push_id(index, |ui| {
                        self.show_label_password(ui, index, texts, actions);
                    });
                }
            });
    }

    fn show_label_password(
        &mut self,
        ui: &mut Ui,
        index: usize,
        texts: &Texts,
        actions: &mut Vec<Action>,
    ) {
        let ignores = self.ignores_password(index);
        let limit = self.settings.text_limit();
        let row = &mut self.label_passwords[index];
        let name = texts.label(&row.name);
        let title_text = texts.password_of.replace("{name}", name);
        ui.horizontal(|ui| {
            let size = vec2(NAME_WIDTH, line_height(ui));
            let title =
                ui.allocate_ui_with_layout(size, Layout::left_to_right(Align::Center), |ui| {
                    ui.set_min_width(NAME_WIDTH);
                    let text = format!("{name} ({})", row.count);
                    ui.add(Label::new(text).truncate()).id
                });
            ui.label(&texts.password);
            password_row::show_field(
                ui,
                Options::new(
                    id(&row.name),
                    title.inner,
                    &title_text,
                    texts.fields(),
                    limit,
                ),
                &mut row.field,
                &mut row.is_shown,
                texts,
                actions,
            );
        });
        password_row::show_messages(ui, &row.field, limit, texts);
        if ignores {
            message::warning(ui, &texts.ignored_password.replace("{name}", name));
        }
    }
}
