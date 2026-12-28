//! Le bloc « Signature » : l'algorithme, puis le secret ou la clé (RG-80 à RG-88, RG-107, RG-112).
//! Les messages sous le champ sont dans `signature_block/`.

use eframe::egui::{Id, Rect, Ui};
use egui_phosphor::regular as icons;

use super::{
    actions::{Action, Copy},
    algorithm_list,
    block_buttons::Clicks,
    field_messages::bottom_messages,
    text_field::{Options, TextField, line_height},
};
use crate::{
    tools::jwt::{
        JwtTool,
        domain::{
            algorithm::{Named, Needs},
            analysis::{ContentKind, Part, Problem},
            signature::{Obstacle, Signature},
        },
        texts::Texts,
    },
    ui::components::{block, icon_button, message},
};

mod key_messages;
mod secret_messages;

/// Entre deux boutons de la ligne de titre.
const BUTTON_GAP: f32 = 4.0;

pub(super) fn secret_id() -> Id {
    Id::unique("jwt_secret")
}

pub(super) fn key_id() -> Id {
    Id::unique("jwt_key")
}

impl JwtTool {
    /// RG-112 : ce que l'algorithme affiché demande.
    pub(super) fn needs(&self) -> Needs {
        match self.algorithm {
            Named::Known(algorithm) => algorithm.needs(),
            Named::Unsupported | Named::Missing => Needs::Nothing,
        }
    }

    /// Le champ affiché dans le bloc.
    pub(super) fn credential_field(&self) -> &TextField {
        match self.needs() {
            Needs::Key(_) => &self.key,
            Needs::Secret | Needs::Nothing => &self.secret,
        }
    }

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
        let mut removes_key = false;
        let mut chosen = None;
        let algorithm = self.algorithm;
        let is_shown = self.is_secret_shown;
        // RG-91, RG-112 : sans rien à saisir, le champ disparaît, mais son texte reste.
        let needs = self.needs();
        let has_field = needs != Needs::Nothing;
        let is_key = matches!(needs, Needs::Key(_));
        let id = if is_key { key_id() } else { secret_id() };
        // RG-86 : une clé reconnue est remplacée par son résumé.
        let summary = self.report.key.summary.filter(|_| is_key);
        let summary = summary.map(|summary| texts.key_summary(summary));
        let can_copy = has_field && !self.credential_field().text().is_empty();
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
                if summary.is_some() {
                    removes_key = icon_button::show(ui, icons::X, &texts.remove_key, None, true);
                } else if has_field {
                    let (icon, text) = match (is_shown, is_key) {
                        (true, false) => (icons::EYE_SLASH, &texts.hide_secret),
                        (false, false) => (icons::EYE, &texts.show_secret),
                        (true, true) => (icons::EYE_SLASH, &texts.hide_key),
                        (false, true) => (icons::EYE, &texts.show_key),
                    };
                    toggles = icon_button::show(ui, icon, text, None, true);
                }
            },
            |ui| {
                if has_field {
                    clicks.copy_and_paste(ui, texts, &texts.signature, can_copy);
                }
            },
            |ui, title| {
                if !has_field {
                    self.no_secret_message(ui, texts);
                    return;
                }
                // RG-166 : le titre, un secret d'une ligne, et ses messages en entier.
                let title_height = area.height() - ui.available_height();
                let messages = bottom_messages(ui, true, |ui| {
                    if is_key {
                        self.key_messages(ui, texts, actions);
                    } else {
                        self.secret_messages(ui, texts, actions);
                    }
                    if self.report.signature == Some(Signature::Impossible(Obstacle::Critical)) {
                        message::warning(ui, &texts.critical);
                    }
                });
                let height = (title_height + line_height(ui) + messages).ceil();
                if self.signature_height.replace(height) != Some(height) {
                    ui.ctx().request_repaint();
                }
                let options = Options {
                    id,
                    title,
                    title_text: &texts.signature,
                    read_only: false,
                    texts,
                    limit,
                    has_numbers: false,
                    has_icons: false,
                    is_masked: !is_shown,
                    summary: summary.as_deref(),
                    dates: &[],
                    describe_date: &|_| String::new(),
                    keeps_previous: false,
                };
                if is_key {
                    actions.extend(self.key.show(ui, &options).map(Action::Key));
                } else {
                    actions.extend(self.secret.show(ui, &options).map(Action::Secret));
                }
            },
        );
        actions.extend(chosen.map(Action::Algorithm));
        if toggles {
            self.is_secret_shown = !self.is_secret_shown;
        }
        let field = if is_key {
            &mut self.key
        } else {
            &mut self.secret
        };
        clicks.apply(ui, field, id, Copy::Secret, actions);
        if removes_key {
            actions.push(Action::RemoveKey);
        }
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

    /// RG-107 : « Signer avec cette clé », si elle pourrait signer ce token et qu'il ne l'est pas avec
    /// elle.
    fn sign_button(&self, ui: &mut Ui, texts: &Texts, actions: &mut Vec<Action>) {
        if self.can_sign() && ui.button(&texts.sign).clicked() {
            actions.push(Action::Sign);
        }
    }

    fn can_sign(&self) -> bool {
        let report = &self.report;
        let has_credential = match self.needs() {
            Needs::Nothing => false,
            Needs::Secret => !self.secret.text().is_empty() && report.secret.problem.is_none(),
            // RG-96
            Needs::Key(_) => report.key.can_sign(),
        };
        let is_unsigned = matches!(
            report.signature,
            Some(Signature::Invalid | Signature::Unsigned)
        );
        is_unsigned
            && has_credential
            && report.header.error.is_none()
            && report.content.error.is_none()
            && report.problem != Some(Problem::NotBase64(Part::Content))
    }
}
