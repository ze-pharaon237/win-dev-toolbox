//! La ligne du haut : les états du token, et « Effacer la page » (RG-76, RG-78, RG-98).

use eframe::egui::{Align, Label, Layout, Ui};
use egui_phosphor::regular as icons;

use super::{content_block, header_block, token_block};
use crate::{
    tools::jwt::{Action, JwtTool, domain::analysis::Signature, texts::Texts},
    ui::components::icon_button,
};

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
                if icon_button::show(ui, icons::ERASER, &texts.clear, None, !self.is_empty()) {
                    let ctx = ui.ctx();
                    self.token.erase(ctx, token_block::id());
                    self.header.erase(ctx, header_block::id());
                    self.content.erase(ctx, content_block::id());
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
            if let Some(signature) = self.report.signature.filter(|_| self.is_known()) {
                let (icon, text) = match signature {
                    Signature::NotVerified => (icons::SEAL_QUESTION, &texts.signature_not_verified),
                    Signature::Unsigned => (icons::SEAL, &texts.unsigned),
                };
                state(ui, format!("{icon} {text}"));
                ui.add_space(8.0);
            }
            if let Some(validity) = self.validity(now) {
                let text = texts.validity(validity, now);
                state(ui, format!("{} {text}", icons::CLOCK));
            }
        });
    }
}

/// Un état passe entier à la ligne si la place manque, sans être coupé.
fn state(ui: &mut Ui, text: String) {
    ui.add(Label::new(text).extend());
}
