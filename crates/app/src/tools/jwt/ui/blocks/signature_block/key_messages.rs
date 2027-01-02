//! Sous la clé PEM : « Signer », puis ce qui ne va pas, sans jamais la citer (RG-84 à RG-88, RG-96).

use eframe::egui::Ui;

use crate::{
    tools::jwt::{
        JwtTool,
        domain::signing::{
            algorithm::Named,
            key::{KeyProblem, RECOMMENDED_RSA},
            signature::Signature,
        },
        texts::Texts,
        ui::{actions::Action, blocks::field_messages::too_long_message},
    },
    ui::components::messages::message,
};

impl JwtTool {
    pub(super) fn has_key_messages(&self) -> bool {
        let notes = &self.report.key;
        self.key.too_long
            || self.key.is_blank()
            || notes.problem.is_some()
            || notes.weak_size().is_some()
            || self.waits_for_a_private_key()
    }

    /// RG-96
    fn waits_for_a_private_key(&self) -> bool {
        let is_waiting = matches!(
            self.report.signature,
            Some(Signature::Stale | Signature::ToSign)
        );
        is_waiting && self.report.key.is_public()
    }

    pub(super) fn key_messages(&self, ui: &mut Ui, texts: &Texts, actions: &mut Vec<Action>) {
        self.sign_button(ui, texts, actions);
        too_long_message(ui, &self.key, self.settings.text_limit(), texts);
        let notes = &self.report.key;
        if self.key.is_blank() {
            message::info(ui, &texts.key_expected);
        }
        if let Some(problem) = notes.problem {
            message::error(ui, &self.key_problem(problem, texts));
        }
        if let Some(bits) = notes.weak_size() {
            let text = texts.key_weak.replace("{bits}", &bits.to_string());
            let minimum = RECOMMENDED_RSA.to_string();
            message::warning(ui, &text.replace("{minimum}", &minimum));
        }
        if self.waits_for_a_private_key() {
            message::info(ui, &texts.key_is_public);
        }
    }

    fn key_problem(&self, problem: KeyProblem, texts: &Texts) -> String {
        let algorithm = match self.algorithm {
            Named::Known(algorithm) => algorithm.name(),
            Named::Unsupported | Named::Missing => &texts.other_algorithm,
        };
        match problem {
            KeyProblem::Unreadable => texts.key_unreadable.clone(),
            KeyProblem::Certificate => texts.key_is_certificate.clone(),
            KeyProblem::Jwk => texts.key_is_jwk.clone(),
            KeyProblem::Encrypted => texts.key_is_encrypted.clone(),
            KeyProblem::OtherType => texts.key_of_other_type.clone(),
            KeyProblem::TooLarge => texts.key_too_large.clone(),
            KeyProblem::TooSmall => texts.key_too_small.replace("{algorithm}", algorithm),
            KeyProblem::WrongType { expected, found } => texts
                .key_of_wrong_type
                .replace("{algorithm}", algorithm)
                .replace("{expected}", expected.name())
                .replace("{found}", found.name()),
        }
    }
}
