//! Le champ « Vault ID » : l'étiquette écrite dans la première ligne du vault (F-42, RG-193).

use eframe::egui::{Id, Ui};

use super::actions::Action;
use crate::{
    tools::ansible_vault::{VaultTool, domain::reading::SHORT_TEXT_LIMIT, texts::Texts},
    ui::components::text_field::{Options, one_line},
};

const WIDTH: f32 = 180.0;
/// Entre le mot de passe et lui.
const GAP: f32 = 16.0;

pub(super) fn id() -> Id {
    Id::unique("vault_label")
}

impl VaultTool {
    pub(super) fn show_vault_id(&mut self, ui: &mut Ui, texts: &Texts, actions: &mut Vec<Action>) {
        ui.add_space(GAP);
        // Sans vault lisible, il n'y a rien à étiqueter.
        let is_enabled = !self.has_unreadable_vault();
        ui.add_enabled_ui(is_enabled, |ui| {
            let title = ui.label(&texts.vault_id).id;
            let options = Options {
                is_single_line: true,
                ..Options::new(
                    id(),
                    title,
                    &texts.vault_id,
                    texts.fields(),
                    SHORT_TEXT_LIMIT,
                )
            };
            let mut place = one_line(ui, WIDTH);
            let change = self.label.show(&mut place, &options);
            actions.extend(change.map(Action::Followed));
        });
    }
}
