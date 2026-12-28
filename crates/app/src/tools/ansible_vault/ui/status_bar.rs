//! La première ligne : l'état du vault, et « Effacer » (RG-200, RG-201).

use eframe::egui::{Align, Layout, Ui};
use egui_phosphor::regular as icons;

use super::actions::Action;
use crate::{
    tools::ansible_vault::{VaultTool, domain::reading::Reading, texts::Texts},
    ui::components::{
        icon_button,
        state_badge::{self, Tone},
    },
};

impl VaultTool {
    pub(super) fn show_status_bar(&self, ui: &mut Ui, texts: &Texts, actions: &mut Vec<Action>) {
        ui.horizontal(|ui| {
            // Le bouton d'abord : l'état a la place qui reste.
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                // Des espaces dans le mot de passe s'effacent aussi.
                let has_text =
                    !self.encrypted.text().is_empty() || !self.password.text().is_empty();
                if icon_button::show(ui, icons::ERASER, &texts.erase, None, has_text) {
                    actions.push(Action::Erase);
                }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    self.show_state(ui, texts);
                });
            });
        });
    }

    /// RG-201 : en toutes lettres, avec une couleur et une icône.
    fn show_state(&self, ui: &mut Ui, texts: &Texts) {
        if self.encrypted.is_blank() {
            ui.weak(&texts.empty_page);
            return;
        }
        let (tone, icon, text) = if self.is_up_to_date() {
            match &self.report.reading {
                Reading::Nothing => return,
                Reading::MissingPassword => {
                    (Tone::Neutral, icons::PASSWORD, &texts.missing_password)
                }
                Reading::Text(_) | Reading::Binary(_) => {
                    (Tone::Good, icons::LOCK_OPEN, &texts.opened)
                }
                // La raison est sous le vault.
                Reading::Failed(_) => (Tone::Bad, icons::PROHIBIT, &texts.failed),
            }
        } else {
            (Tone::Warning, icons::HOURGLASS, &texts.out_of_date)
        };
        state_badge::show(ui, tone, icon, text);
    }
}
