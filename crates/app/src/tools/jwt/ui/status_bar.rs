//! La ligne du haut : les états du token, et « Effacer la page » (RG-76, RG-78, RG-98).

use eframe::egui::{Align, Layout, Ui};
use egui_phosphor::regular as icons;

use super::{actions::Action, content_block, header_block, signature_block, token_block};
use crate::{
    tools::jwt::{
        JwtTool,
        domain::{dates::Validity, signature::Signature},
        texts::Texts,
    },
    ui::components::{
        icon_button,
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
        actions: &mut Vec<Action>,
    ) {
        ui.horizontal(|ui| {
            // Le bouton d'abord : les états ont la place qui reste.
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let has_text = !self.is_empty() || !self.secret.text().is_empty();
                if icon_button::show(ui, icons::ERASER, &texts.clear, None, has_text) {
                    let ctx = ui.ctx();
                    self.token.erase(ctx, token_block::id());
                    self.header.erase(ctx, header_block::id());
                    self.content.erase(ctx, content_block::id());
                    self.secret.erase(ctx, signature_block::id());
                    actions.push(Action::Clear);
                }
                ui.with_layout(Layout::top_down(Align::Min), |ui| {
                    self.show_states(ui, texts, now);
                });
            });
        });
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
                    Signature::ToSign => (icons::SEAL_QUESTION, &texts.to_sign),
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
