//! La barre du haut : l'état du vault, « Effacer », puis un ou plusieurs mots de passe (RG-200, RG-201,
//! RG-511).

use eframe::egui::{Align, Layout, Ui, vec2};
use egui_phosphor::regular as icons;

use super::actions::Action;
use crate::{
    tools::ansible_vault::{
        VaultTool,
        domain::{linked::State, vault::pasted_text::has_ignored_label},
        texts::Texts,
    },
    ui::components::{
        buttons::icon_button,
        card,
        state_badge::{self, Tone},
        text_field::line_height,
    },
};

pub mod label_passwords;
pub mod password_row;

/// RG-511 : à partir de cette largeur, l'état, le mot de passe et « Effacer » tiennent sur une ligne.
const ONE_LINE_WIDTH: f32 = 1000.0;
/// RG-550 : la place en plus pour l'avertissement.
const WARNING_WIDTH: f32 = 220.0;
/// Entre l'état et le mot de passe.
const GAP: f32 = 16.0;

impl VaultTool {
    pub(super) fn show_status_bar(
        &mut self,
        ui: &mut Ui,
        texts: &Texts,
        actions: &mut Vec<Action>,
    ) {
        // Relu seulement quand « Chiffré » change : il peut être très gros.
        let revision = self.encrypted.revision();
        if self.ignored_label.0 != revision {
            self.ignored_label = (revision, has_ignored_label(self.encrypted.text()));
        }
        // RG-500, RG-511
        card::bar(ui, |ui| {
            let has_several = self.label_passwords.len() > 1;
            let warning = if self.ignored_label.1 {
                WARNING_WIDTH
            } else {
                0.0
            };
            let is_one_line = !has_several && ui.available_width() >= ONE_LINE_WIDTH + warning;
            self.show_first_line(ui, is_one_line, texts, actions);
            if has_several {
                self.show_label_passwords(ui, texts, actions);
                return;
            }
            if !is_one_line {
                ui.horizontal(|ui| self.show_password_row(ui, texts, actions));
            }
            self.show_password_messages(ui, texts);
        });
    }

    fn show_first_line(
        &mut self,
        ui: &mut Ui,
        has_fields: bool,
        texts: &Texts,
        actions: &mut Vec<Action>,
    ) {
        let height = if has_fields {
            line_height(ui)
        } else {
            ui.spacing().interact_size.y
        };
        let size = vec2(ui.available_width(), height);
        let left_to_right = Layout::left_to_right(Align::Center);
        ui.allocate_ui_with_layout(size, left_to_right, |ui| {
            // Le bouton d'abord : l'état a la place qui reste.
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                // Des espaces dans le mot de passe s'effacent aussi.
                let has_text = [&self.encrypted, &self.password, &self.clear, &self.name]
                    .into_iter()
                    .chain(self.label_passwords.iter().map(|row| &row.field))
                    .any(|field| !field.text().is_empty());
                if icon_button::show(ui, icons::ERASER, &texts.erase, None, has_text) {
                    actions.push(Action::Erase);
                }
                ui.with_layout(left_to_right, |ui| {
                    self.show_state(ui, texts);
                    if self.ignored_label.1 && self.is_up_to_date() {
                        let text = &texts.ignored_vault_id;
                        state_badge::show(ui, Tone::Warning, icons::WARNING, text)
                            .on_hover_text(&texts.ignored_vault_id_help);
                    }
                    if has_fields {
                        ui.add_space(GAP);
                        self.show_password_row(ui, texts, actions);
                    }
                });
            });
        });
    }

    /// RG-201 : en toutes lettres, avec une couleur et une icône.
    fn show_state(&self, ui: &mut Ui, texts: &Texts) {
        // RG-213
        if self.is_cache_lost {
            state_badge::show(ui, Tone::Bad, icons::X_CIRCLE, &texts.cache_lost);
            return;
        }
        if self.encrypted.is_blank() && (self.must_read || self.clear.text().is_empty()) {
            ui.weak(&texts.empty_page);
            return;
        }
        // RG-508 : il attend une correction, ou « Réessayer ».
        let out_of_date = (Tone::Warning, icons::WARNING, &texts.out_of_date);
        let (mut tone, icon, text) = if self.is_slow() {
            (Tone::Pending, icons::HOURGLASS, &texts.common().computing)
        } else if self.is_waiting() {
            // RG-507 : rien à corriger, la saisie n'est pas finie ou le calcul arrive.
            (Tone::Pending, icons::PENCIL_SIMPLE, &texts.typing)
        } else if self.interruption.is_some() {
            out_of_date
        } else {
            match &self.state {
                State::Nothing => return,
                State::MissingPassword => (Tone::Neutral, icons::PASSWORD, &texts.missing_password),
                // La raison est sous le vault.
                State::Failed(_) | State::NoneOpened => (Tone::Bad, icons::PROHIBIT, &texts.failed),
                // RG-225 : la raison est près du champ.
                State::AlreadyAVault => out_of_date,
                _ if !self.shape().is_allowed(self.known.original.as_deref()) => out_of_date,
                State::Opened => (Tone::Good, icons::LOCK_OPEN, &texts.opened),
                State::Encrypted => (Tone::Good, icons::LOCK, &texts.encrypted_state),
                State::NewPassword => (Tone::Warning, icons::KEY, &texts.new_password),
            }
        };
        let list = self.list.as_ref().filter(|_| self.is_up_to_date());
        let Some(list) = list else {
            state_badge::show(ui, tone, icon, text);
            return;
        };
        // RG-206 : le total, qui remplace « Déchiffré ».
        let (count, total) = (list.opened_count(), list.len());
        if tone == Tone::Good && count < total {
            tone = Tone::Warning;
        }
        let opened = texts.opened_values(count, total);
        let text = if self.state == State::Opened {
            opened
        } else {
            format!("{text} · {opened}")
        };
        state_badge::show(ui, tone, icon, &text);
    }
}
