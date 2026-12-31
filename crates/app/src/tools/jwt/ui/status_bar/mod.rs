//! La ligne au-dessus des blocs : le bouton qui rouvre le panneau, les états du token, la liste des
//! anciens tokens et « Effacer la page » (RG-76, RG-78, RG-98, RG-130, RG-137, RG-165, RG-168).

use eframe::egui::{Align, Layout, Ui};
use egui_phosphor::regular as icons;

use super::{
    actions::Action,
    pages::{old_tokens_list, pages_panel::PageAction},
};
use crate::{
    tools::jwt::{
        JwtTool,
        domain::{
            signing::{algorithm::Needs, signature::Signature},
            token::dates::Validity,
        },
        texts::Texts,
    },
    ui::components::{
        buttons::icon_button,
        card,
        state_badge::{self, Tone},
    },
};

#[cfg(test)]
#[path = "status_bar_test.rs"]
mod status_bar_test;

impl JwtTool {
    /// Les états, et « Effacer la page » toujours visible à leur droite (RG-98).
    pub(super) fn show_status_bar(
        &mut self,
        ui: &mut Ui,
        texts: &Texts,
        now: i64,
        is_ready: bool,
        actions: &mut Vec<Action>,
        page_actions: &mut Vec<PageAction>,
    ) {
        let line = |ui: &mut Ui| {
            // RG-137 : à gauche des états, là où le panneau reviendra.
            if self.settings.has_history
                && !self.settings.is_panel_open
                && icon_button::discreet(ui, icons::CARET_DOUBLE_RIGHT, &texts.show_pages)
            {
                page_actions.push(PageAction::TogglePanel);
            }
            if !is_ready {
                ui.weak(&texts.common().opening);
                return;
            }
            // Les boutons d'abord : les états ont la place qui reste.
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let has_text = self.summary().has_text;
                if icon_button::show(ui, icons::ERASER, &texts.clear, None, has_text) {
                    actions.push(Action::Clear);
                }
                // RG-120 : sans historique, il n'y a pas d'anciens tokens.
                if self.settings.has_history {
                    actions.extend(old_tokens_list::show(ui, texts, &self.old_tokens, now));
                }
                ui.with_layout(Layout::top_down(Align::Min), |ui| {
                    self.show_states(ui, texts, now);
                });
            });
        };
        // RG-500
        card::bar(ui, |ui| ui.horizontal(line));
    }

    /// RG-76, RG-78 : la signature et la validité dans le temps, chacune en toutes lettres.
    fn show_states(&self, ui: &mut Ui, texts: &Texts, now: i64) {
        ui.horizontal_wrapped(|ui| {
            // La ligne garde sa hauteur quand il n'y a rien à dire.
            ui.set_min_height(ui.spacing().interact_size.y);
            if self.is_empty() {
                ui.weak(&texts.empty_page);
                return;
            }
            if let Some(signature) = self
                .report
                .signature
                .filter(|_| self.interruption.is_none())
            {
                let (icon, text) = match signature {
                    Signature::NotVerified => (icons::SEAL_QUESTION, &texts.signature_not_verified),
                    Signature::Valid => (icons::SEAL_CHECK, &texts.signature_valid),
                    Signature::Invalid => (icons::SEAL_WARNING, &texts.signature_invalid),
                    Signature::Stale => (icons::SEAL_WARNING, &texts.signature_stale),
                    Signature::ToSign => {
                        let text = match self.needs() {
                            Needs::Key(_) => &texts.to_sign_with_key,
                            Needs::Secret | Needs::Nothing => &texts.to_sign,
                        };
                        (icons::SEAL_QUESTION, text)
                    }
                    Signature::Unsigned => (icons::SEAL, &texts.unsigned),
                    // La raison est dans le bloc « Signature ».
                    Signature::Impossible(_) => (icons::PROHIBIT, &texts.impossible),
                };
                // RG-79 : grisé tant qu'il ne correspond pas à ce qui est à l'écran.
                let tone = if self.is_waiting() {
                    Tone::Pending
                } else {
                    signature_tone(signature)
                };
                state_badge::show(ui, tone, icon, text);
            }
            if let Some(validity) = self.validity(now) {
                let text = texts.validity(validity, now);
                state_badge::show(ui, validity_tone(validity), icons::CLOCK, &text);
            }
        });
    }
}

/// RG-160 : « Non signé » est un état normal, sans alerte (RG-77).
fn signature_tone(signature: Signature) -> Tone {
    match signature {
        Signature::Valid => Tone::Good,
        Signature::NotVerified | Signature::Unsigned => Tone::Neutral,
        Signature::ToSign | Signature::Stale | Signature::Impossible(_) => Tone::Warning,
        Signature::Invalid => Tone::Bad,
    }
}

/// RG-160
fn validity_tone(validity: Validity) -> Tone {
    match validity {
        Validity::Current { .. } => Tone::Good,
        Validity::NoExpiry => Tone::Neutral,
        Validity::NotYet { .. } => Tone::Warning,
        Validity::Expired { .. } => Tone::Bad,
    }
}
