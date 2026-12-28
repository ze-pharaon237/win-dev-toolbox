//! La page de l'outil : l'état, le mot de passe, puis les deux blocs. Elle ne fait que placer les
//! éléments.

use eframe::egui::{Id, Ui};

use super::actions::Action;
use crate::{
    tools::ansible_vault::{VaultTool, domain::settings::Sizes, texts::Texts},
    ui::components::splitter::{Direction, Splitter},
};

/// La séparation entre « Chiffré » et « Clair ».
pub fn columns(sizes: &Sizes) -> Splitter {
    Splitter::new(Direction::Columns, 0.5).with_size(sizes.columns)
}

impl VaultTool {
    /// RG-138 : les tailles sont retenues une fois la souris relâchée.
    pub(in crate::tools::ansible_vault) fn keep_sizes(&mut self, ui: &Ui) {
        if !ui.input(|input| input.pointer.any_down()) {
            self.settings.sizes.columns = self.columns.size();
        }
    }

    pub(in crate::tools::ansible_vault) fn show(
        &mut self,
        ui: &mut Ui,
        texts: &Texts,
    ) -> Vec<Action> {
        let mut actions = Vec::new();
        self.show_status_bar(ui, texts, &mut actions);
        self.show_password_row(ui, texts, &mut actions);
        let area = ui.available_rect_before_wrap();
        ui.advance_cursor_after_rect(area);
        let id = Id::unique("vault_columns");
        let [left, right] = self.columns.show(ui, id, area);
        self.show_encrypted(ui, left, texts, &mut actions);
        self.show_clear(ui, right, texts, &mut actions);
        actions
    }
}
