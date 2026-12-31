//! Sous le secret d'un algorithme `HS…` : son encodage, « Signer », puis ce qui ne va pas (RG-81,
//! RG-83, RG-87).

use eframe::egui::Ui;

use crate::{
    tools::jwt::{
        JwtTool,
        domain::signing::secret::{Encoding, SecretProblem},
        texts::Texts,
        ui::{actions::Action, blocks::field_messages::too_long_message},
    },
    ui::components::messages::message,
};

impl JwtTool {
    pub(super) fn secret_messages(&self, ui: &mut Ui, texts: &Texts, actions: &mut Vec<Action>) {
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
            self.sign_button(ui, texts, actions);
        });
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
