//! Le bloc « Signature » : l'algorithme, puis le secret ou la clé (RG-80 à RG-88, RG-107, RG-112).
//! Les messages sous le champ sont dans `signature_block/`.

use eframe::egui::{Button, Id, Rect, RichText, Ui};
use egui_phosphor::regular as icons;

use super::algorithm_list;
use crate::{
    tools::jwt::{
        JwtTool,
        domain::{
            analysis::{ContentKind, Part, Problem},
            signing::{
                algorithm::{Named, Needs},
                secret::Encoding,
                signature::{Obstacle, Signature},
            },
        },
        texts::Texts,
        themes,
        ui::actions::{Action, Copy},
    },
    ui::{
        components::{
            block,
            buttons::{block_buttons::Clicks, icon_button},
            grouped_choice,
            messages::{field_messages::bottom_messages, message},
            text_field::{Options, TextField, line_height},
        },
        theme,
    },
};

/// RG-718 : la place du titre, de l'algorithme et des trois boutons.
const OTHERS_WIDTH: f32 = 300.0;

mod key_messages;
mod secret_messages;

pub(in crate::tools::jwt::ui) fn secret_id() -> Id {
    Id::unique("jwt_secret")
}

pub(in crate::tools::jwt::ui) fn key_id() -> Id {
    Id::unique("jwt_key")
}

impl JwtTool {
    /// RG-112 : ce que l'algorithme affiché demande.
    pub(in crate::tools::jwt::ui) fn needs(&self) -> Needs {
        match self.algorithm {
            Named::Known(algorithm) => algorithm.needs(),
            Named::Unsupported | Named::Missing => Needs::Nothing,
        }
    }

    /// Le champ affiché dans le bloc.
    pub(in crate::tools::jwt::ui) fn credential_field(&self) -> &TextField {
        match self.needs() {
            Needs::Key(_) => &self.key,
            Needs::Secret | Needs::Nothing => &self.secret,
        }
    }

    pub(in crate::tools::jwt::ui) fn show_signature(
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
        let color = theme::tool_color(ui.visuals(), themes::SIGNATURE);
        // RG-718 : sur une ligne, ou « Texte », « Base64 » et les boutons sous le titre.
        let encodings = [
            (Encoding::Text, texts.secret_text.as_str()),
            (Encoding::Base64, texts.secret_base64.as_str()),
        ];
        let has_encodings = needs == Needs::Secret;
        let current = self.encoding;
        let mut encoding = None;
        block::frame(ui, area, &texts.signature, |ui| {
            let encodings_width = if has_encodings {
                grouped_choice::width(ui, encodings.iter().map(|(_, text)| *text))
            } else {
                0.0
            };
            let is_one_line = encodings_width + OTHERS_WIDTH <= ui.available_width();
            let mut show_encodings = |ui: &mut Ui| {
                if has_encodings {
                    encoding = grouped_choice::show(ui, current, &encodings, true);
                }
            };
            let mut show_buttons = |ui: &mut Ui| {
                if summary.is_some() {
                    removes_key = icon_button::show(ui, icons::X, &texts.remove_key, None, true);
                } else {
                    // RG-498 : grisés sans rien à saisir, jamais cachés.
                    let (icon, text) = match (is_shown, is_key) {
                        (true, false) => (icons::EYE_SLASH, &texts.hide_secret),
                        (false, false) => (icons::EYE, &texts.show_secret),
                        (true, true) => (icons::EYE_SLASH, &texts.hide_key),
                        (false, true) => (icons::EYE, &texts.show_key),
                    };
                    toggles = icon_button::show(ui, icon, text, None, has_field);
                }
                let name = &texts.signature;
                clicks.show(ui, texts.fields(), name, can_copy, has_field);
            };
            let text = RichText::new(&texts.signature).color(color);
            let title = if is_one_line {
                let left = |ui: &mut Ui| {
                    let title = block::title(ui, text);
                    show_encodings(ui);
                    title
                };
                block::title_line(ui, left, |ui| {
                    chosen = algorithm_list::show(ui, texts, algorithm, can_choose);
                    show_buttons(ui);
                })
            } else {
                let title = block::title_line(
                    ui,
                    |ui| block::title(ui, text),
                    |ui| chosen = algorithm_list::show(ui, texts, algorithm, can_choose),
                );
                block::title_line(ui, show_encodings, show_buttons);
                title
            };
            if !has_field {
                self.no_secret_message(ui, texts);
                return;
            }
            // RG-166 : le titre, un secret d'une ligne, et ses messages en entier.
            let title_height = area.height() - ui.available_height();
            let messages = bottom_messages(ui, self.has_signature_messages(is_key), |ui| {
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
                is_masked: !is_shown,
                summary: summary.as_deref(),
                ..Options::new(id, title, &texts.signature, texts.fields(), limit)
            };
            if is_key {
                actions.extend(self.key.show(ui, &options).map(Action::Key));
            } else {
                actions.extend(self.secret.show(ui, &options).map(Action::Secret));
            }
        });
        actions.extend(encoding.map(Action::Encoding));
        actions.extend(chosen.map(Action::Algorithm));
        if toggles {
            self.is_secret_shown = !self.is_secret_shown;
        }
        let field = if is_key {
            &mut self.key
        } else {
            &mut self.secret
        };
        if clicks.apply(ui, field) {
            actions.push(Action::Copy(Copy::Secret));
        }
        if removes_key {
            actions.push(Action::RemoveKey);
        }
    }

    /// Sans message, rien ne doit être posé sur le bas du champ : il prendrait le clic.
    fn has_signature_messages(&self, is_key: bool) -> bool {
        let is_critical = self.report.signature == Some(Signature::Impossible(Obstacle::Critical));
        let has_own = if is_key {
            self.has_key_messages()
        } else {
            self.has_secret_messages()
        };
        is_critical || has_own || self.can_sign()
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
        if !self.can_sign() {
            return;
        }
        let selection = ui.visuals().selection;
        let text = RichText::new(&texts.sign).color(selection.stroke.color);
        if ui.add(Button::new(text).fill(selection.bg_fill)).clicked() {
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
