//! La barre du haut : l'état, le mot de passe et « Effacer » (RG-201, RG-719, RG-734, RG-735).

use eframe::egui::Ui;
use egui_phosphor::regular as icons;

use super::actions::Action;
use crate::{
    tools::ansible_vault::{
        VaultTool,
        domain::{linked::State, vault::pasted_text::has_ignored_label},
        texts::Texts,
    },
    ui::components::{
        buttons::icon_button::{self, Look},
        card,
        sides::{self, Side},
        state_badge::{self, Tone},
        top_bar,
    },
};

pub mod label_passwords;
pub mod password_row;

/// RG-734 : à partir de cette largeur, l'état, le mot de passe et « Effacer » tiennent sur une ligne.
const ONE_LINE_WIDTH: f32 = 700.0;
/// RG-550 : la place en plus pour l'avertissement.
const WARNING_WIDTH: f32 = 220.0;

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
        if self.label_passwords.len() > 1 {
            // RG-735 : chaque champ a son fond, comme dans un bloc.
            card::bar(ui, |ui| {
                top_bar::line(ui, |ui| {
                    sides::show(ui, |ui, side| match side {
                        Side::Left => drop(self.show_states(ui, texts)),
                        Side::Right => self.show_erase(ui, texts, actions),
                    });
                });
                self.show_label_passwords(ui, texts, actions);
            });
            return;
        }
        top_bar::show(ui, |ui| {
            let warning = if self.ignored_label.1 {
                WARNING_WIDTH
            } else {
                0.0
            };
            let is_one_line = ui.available_width() >= ONE_LINE_WIDTH + warning;
            if !is_one_line {
                top_bar::line(ui, |ui| self.show_states(ui, texts));
            }
            top_bar::line(ui, |ui| {
                sides::show(ui, |ui, side| match side {
                    Side::Left => {
                        if is_one_line && self.show_states(ui, texts) {
                            top_bar::separator(ui);
                        }
                        self.show_password(ui, texts, actions);
                    }
                    Side::Right => {
                        self.show_eye_and_label(ui, texts);
                        top_bar::separator(ui);
                        self.show_erase(ui, texts, actions);
                    }
                });
            });
            self.show_password_messages(ui, texts);
        });
    }

    fn show_erase(&self, ui: &mut Ui, texts: &Texts, actions: &mut Vec<Action>) {
        // Des espaces dans le mot de passe s'effacent aussi.
        let has_text = [&self.encrypted, &self.password, &self.clear, &self.name]
            .into_iter()
            .chain(self.label_passwords.iter().map(|row| &row.field))
            .any(|field| !field.text().is_empty());
        let (icon, look) = (icons::ERASER, Look::Removal);
        if icon_button::styled(ui, icon, &texts.erase, None, has_text, look) {
            actions.push(Action::Erase);
        }
    }

    /// Un ou deux états, séparés par un trait. Rend faux s'il n'y a rien à dire.
    fn show_states(&self, ui: &mut Ui, texts: &Texts) -> bool {
        let has_state = self.show_state(ui, texts);
        let has_warning = self.ignored_label.1 && self.is_up_to_date();
        if has_warning {
            if has_state {
                top_bar::separator(ui);
            }
            let text = &texts.ignored_vault_id;
            state_badge::show(ui, Tone::Warning, icons::WARNING, text)
                .on_hover_text(&texts.ignored_vault_id_help);
        }
        has_state || has_warning
    }

    /// RG-201 : en toutes lettres, avec une couleur et une icône.
    fn show_state(&self, ui: &mut Ui, texts: &Texts) -> bool {
        // RG-213
        if self.is_cache_lost {
            state_badge::show(ui, Tone::Bad, icons::X_CIRCLE, &texts.cache_lost);
            return true;
        }
        if self.encrypted.is_blank() && (self.must_read || self.clear.text().is_empty()) {
            ui.weak(&texts.empty_page);
            return true;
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
                State::Nothing => return false,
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
            return true;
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
        true
    }
}
