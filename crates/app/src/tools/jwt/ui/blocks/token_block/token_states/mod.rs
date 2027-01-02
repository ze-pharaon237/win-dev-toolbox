//! Les états du token, sur sa ligne de titre : la signature et la validité (RG-76, RG-78, RG-716).

use eframe::egui::{Label, RichText, Ui};
use egui_phosphor::regular as icons;

use crate::{
    tools::jwt::{
        JwtTool,
        domain::{
            signing::{algorithm::Needs, signature::Signature},
            token::dates::Validity,
        },
        texts::Texts,
    },
    ui::components::state_badge::{self, Tone},
};

#[cfg(test)]
#[path = "token_states_test.rs"]
mod token_states_test;

impl JwtTool {
    /// RG-76, RG-78 : la signature et la validité dans le temps, chacune en toutes lettres.
    pub(super) fn show_states(&self, ui: &mut Ui, texts: &Texts, now: i64) {
        if self.is_empty() {
            let text = RichText::new(&texts.empty_page).weak();
            ui.add(Label::new(text).truncate());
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
            state_badge::show_cut(ui, tone, icon, text);
        }
        if let Some(validity) = self.validity(now) {
            let text = texts.validity(validity, now);
            state_badge::show_cut(ui, validity_tone(validity), icons::CLOCK, &text);
        }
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
