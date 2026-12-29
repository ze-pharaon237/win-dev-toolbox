//! La première ligne : l'état du vault, et « Effacer » (RG-200, RG-201).

use eframe::egui::{Align, Layout, Ui};
use egui_phosphor::regular as icons;

use super::actions::Action;
use crate::{
    tools::ansible_vault::{VaultTool, domain::linked::State, texts::Texts},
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
                let has_text = [
                    &self.encrypted,
                    &self.password,
                    &self.clear,
                    &self.label,
                    &self.name,
                ]
                .iter()
                .any(|field| !field.text().is_empty());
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
        if self.encrypted.is_blank() && (self.must_read || self.clear.text().is_empty()) {
            ui.weak(&texts.empty_page);
            return;
        }
        let out_of_date = (Tone::Warning, icons::HOURGLASS, &texts.out_of_date);
        let (tone, icon, text) = if self.is_up_to_date() {
            match &self.state {
                State::Nothing => return,
                State::MissingPassword => (Tone::Neutral, icons::PASSWORD, &texts.missing_password),
                // La raison est sous le vault.
                State::Failed(_) => (Tone::Bad, icons::PROHIBIT, &texts.failed),
                // RG-225 : la raison est près du champ.
                State::AlreadyAVault => out_of_date,
                _ if !self.shape().is_allowed(self.known.original.as_deref()) => out_of_date,
                State::Opened => (Tone::Good, icons::LOCK_OPEN, &texts.opened),
                State::Encrypted => (Tone::Good, icons::LOCK, &texts.encrypted_state),
                State::NewPassword => (Tone::Warning, icons::KEY, &texts.new_password),
            }
        } else {
            out_of_date
        };
        state_badge::show(ui, tone, icon, text);
    }
}
