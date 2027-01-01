//! La page de l'outil : la barre du haut, puis les deux blocs. Elle ne fait que placer les
//! éléments.

use eframe::egui::{Id, Ui};

use super::actions::Action;
use crate::{
    tools::ansible_vault::{VaultTool, domain::settings::Sizes, texts::Texts},
    ui::components::{
        block,
        splitter::{Direction, Splitter},
        text_field,
    },
};

/// RG-510 : une ligne de chiffres et son retrait, dans une valeur YAML (RG-192).
const VAULT_WIDTH: usize = 90;
/// La place des numéros de ligne : la colonne ne bouge pas quand le vault grandit.
const VAULT_LINES: usize = 999;

/// La séparation entre « Chiffré » et « Clair ».
pub fn columns(sizes: &Sizes) -> Splitter {
    Splitter::new(Direction::Columns, 0.5).with_size(sizes.columns)
}

/// RG-226 : la séparation entre la liste des valeurs et celle qui est ouverte.
pub fn value_rows(sizes: &Sizes) -> Splitter {
    Splitter::new(Direction::Rows, 0.5)
        .with_minimums([120.0, 130.0])
        .with_size(sizes.values)
}

impl VaultTool {
    /// RG-138 : les tailles sont retenues une fois la souris relâchée.
    pub(in crate::tools::ansible_vault) fn keep_sizes(&mut self, ui: &Ui) {
        if !ui.input(|input| input.pointer.any_down()) {
            self.settings.sizes.columns = self.columns.size();
            self.settings.sizes.values = self.value_rows.size();
        }
    }

    pub(in crate::tools::ansible_vault) fn show(
        &mut self,
        ui: &mut Ui,
        texts: &Texts,
    ) -> Vec<Action> {
        let mut actions = Vec::new();
        self.show_status_bar(ui, texts, &mut actions);
        self.show_copy_warning(ui, texts);
        let area = ui.available_rect_before_wrap();
        ui.advance_cursor_after_rect(area);
        // RG-510
        let vault = text_field::width_for(ui, VAULT_WIDTH, VAULT_LINES);
        self.columns.keep_first(vault + 2.0 * block::PADDING);
        let id = Id::unique("vault_columns");
        let [left, right] = self.columns.show(ui, id, area);
        self.show_encrypted(ui, left, texts, &mut actions);
        self.show_clear(ui, right, texts, &mut actions);
        actions
    }
}
