//! Le bloc « Signature » : l'algorithme et le secret (RG-80 à RG-87, RG-107).

use eframe::egui::{Id, Rect, Ui};
use egui_phosphor::regular as icons;

use super::{
    actions::{Action, Copy},
    algorithm_list,
    block_buttons::Clicks,
    field_messages::{bottom_messages, too_long_message},
    text_field::{Options, line_height},
};
use crate::{
    tools::jwt::{
        JwtTool,
        domain::{
            algorithm::{Algorithm, Named},
            analysis::{ContentKind, Part, Problem},
            secret::{Encoding, SecretProblem},
            signature::{Obstacle, Signature},
        },
        texts::Texts,
    },
    ui::components::{block, icon_button, message},
};

/// Entre deux boutons de la ligne de titre.
const BUTTON_GAP: f32 = 4.0;

pub(super) fn id() -> Id {
    Id::unique("jwt_secret")
}

impl JwtTool {
    pub(super) fn show_signature(
        &mut self,
        ui: &mut Ui,
        area: Rect,
        texts: &Texts,
        actions: &mut Vec<Action>,
    ) {
        let mut clicks = Clicks::default();
        let limit = self.settings.text_limit();
        let mut toggles = false;
        let mut chosen = None;
        let algorithm = self.algorithm;
        let is_shown = self.is_secret_shown;
        // RG-91, RG-112 : sans secret à saisir, le champ disparaît, mais son texte reste.
        let takes_secret = match algorithm {
            Named::Known(algorithm) => algorithm != Algorithm::None,
            Named::Unsupported | Named::Missing => false,
        };
        let can_copy = takes_secret && !self.secret.text().is_empty();
        // Rien ne s'écrit dans un en-tête incorrect, ni dans un token chiffré (RG-101).
        let is_encrypted = self.kind == ContentKind::Encrypted;
        let can_choose = self.report.header.error.is_none() && !is_encrypted;
        block::show(
            ui,
            area,
            &texts.signature,
            |ui| {
                // Colonne au plus étroit, tout doit tenir à côté du titre (RG-138).
                ui.spacing_mut().item_spacing.x = BUTTON_GAP;
                chosen = algorithm_list::show(ui, texts, algorithm, can_choose);
                if takes_secret {
                    let (icon, text) = if is_shown {
                        (icons::EYE_SLASH, &texts.hide_secret)
                    } else {
                        (icons::EYE, &texts.show_secret)
                    };
                    toggles = icon_button::show(ui, icon, text, None, true);
                }
            },
            |ui| {
                if takes_secret {
                    clicks.copy_and_paste(ui, texts, &texts.signature, can_copy);
                }
            },
            |ui, title| {
                if !takes_secret {
                    self.no_secret_message(ui, texts);
                    return;
                }
                // RG-166 : le titre, un secret d'une ligne, et ses messages en entier.
                let title_height = area.height() - ui.available_height();
                let messages =
                    bottom_messages(ui, true, |ui| self.secret_messages(ui, texts, actions));
                let height = (title_height + line_height(ui) + messages).ceil();
                if self.signature_height.replace(height) != Some(height) {
                    ui.ctx().request_repaint();
                }
                let options = Options {
                    id: id(),
                    title,
                    title_text: &texts.signature,
                    read_only: false,
                    texts,
                    limit,
                    has_numbers: false,
                    has_icons: false,
                    is_masked: !self.is_secret_shown,
                    dates: &[],
                    describe_date: &|_| String::new(),
                    keeps_previous: false,
                };
                actions.extend(self.secret.show(ui, &options).map(Action::Secret));
            },
        );
        actions.extend(chosen.map(Action::Algorithm));
        if toggles {
            self.is_secret_shown = !self.is_secret_shown;
        }
        clicks.apply(ui, &mut self.secret, id(), Copy::Secret, actions);
    }

    fn no_secret_message(&self, ui: &mut Ui, texts: &Texts) {
        if self.kind == ContentKind::Encrypted {
            message::info(ui, &texts.encrypted);
            return;
        }
        match self.algorithm {
            Named::Known(_) => message::info(ui, &texts.no_secret_needed),
            Named::Unsupported => message::warning(ui, &texts.unsupported_algorithm),
            Named::Missing => message::warning(ui, &texts.missing_algorithm),
        }
    }

    /// Sous le secret : son encodage et « Signer » sur une ligne, puis ce qui ne va pas.
    fn secret_messages(&self, ui: &mut Ui, texts: &Texts, actions: &mut Vec<Action>) {
        // RG-83
        ui.horizontal_wrapped(|ui| {
            ui.label(&texts.secret_in);
            for (encoding, text) in [
                (Encoding::Text, &texts.secret_text),
                (Encoding::Base64, &texts.secret_base64),
            ] {
                let is_current = self.encoding == encoding;
                if ui.radio(is_current, text).clicked() && !is_current {
                    actions.push(Action::Encoding(encoding));
                }
            }
            if self.can_sign() && ui.button(&texts.sign).clicked() {
                actions.push(Action::Sign);
            }
        });
        too_long_message(ui, &self.secret, self.settings.text_limit(), texts);
        let notes = &self.report.secret;
        match notes.problem {
            Some(SecretProblem::NotBase64) => message::error(ui, &texts.secret_not_base64),
            Some(SecretProblem::IsKey) => message::error(ui, &texts.secret_is_key),
            None => {}
        }
        if self.report.signature == Some(Signature::Impossible(Obstacle::Critical)) {
            message::warning(ui, &texts.critical);
        }
        if let Some((size, minimum)) = notes.too_short {
            let text = texts.secret_too_short.replace("{size}", &texts.size(size));
            message::warning(ui, &text.replace("{minimum}", &texts.size(minimum)));
        }
        if notes.has_outer_space {
            message::warning(ui, &texts.secret_outer_space);
        }
    }

    /// RG-107 : la clé pourrait signer ce token, mais il ne l'est pas avec elle.
    fn can_sign(&self) -> bool {
        let report = &self.report;
        let is_unsigned = matches!(
            report.signature,
            Some(Signature::Invalid | Signature::Unsigned)
        );
        is_unsigned
            && !self.secret.text().is_empty()
            && report.secret.problem.is_none()
            && report.header.error.is_none()
            && report.content.error.is_none()
            && report.problem != Some(Problem::NotBase64(Part::Content))
    }
}
