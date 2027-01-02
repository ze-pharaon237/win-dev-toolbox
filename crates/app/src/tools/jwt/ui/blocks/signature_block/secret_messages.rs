//! Sous le secret d'un algorithme `HS…` : « Signer », puis ce qui ne va pas (RG-81,
//! RG-83, RG-87).

use eframe::egui::Ui;

use crate::{
    tools::jwt::{
        JwtTool,
        domain::signing::secret::SecretProblem,
        texts::Texts,
        ui::{actions::Action, blocks::field_messages::too_long_message},
    },
    ui::components::messages::message,
};

impl JwtTool {
    pub(super) fn has_secret_messages(&self) -> bool {
        let notes = &self.report.secret;
        self.secret.too_long
            || notes.problem.is_some()
            || notes.too_short.is_some()
            || notes.has_outer_space
    }

    pub(super) fn secret_messages(&self, ui: &mut Ui, texts: &Texts, actions: &mut Vec<Action>) {
        self.sign_button(ui, texts, actions);
        too_long_message(ui, &self.secret, self.settings.text_limit(), texts);
        let notes = &self.report.secret;
        match notes.problem {
            Some(SecretProblem::NotBase64) => message::error(ui, &texts.secret_not_base64),
            Some(SecretProblem::IsKey) => message::error(ui, &texts.secret_is_key),
            None => {}
        }
        if let Some((size, minimum)) = notes.too_short {
            let text = texts.secret_too_short.replace("{size}", &texts.size(size));
            message::warning(ui, &text.replace("{minimum}", &texts.size(minimum)));
        }
        if notes.has_outer_space {
            message::warning(ui, &texts.secret_outer_space);
        }
    }
}
