//! La première ligne : choisir un fichier ou un dossier, le tag, la date de la base et l'espace occupé
//! (RG-240, RG-242, RG-247, RG-280, RG-286).

use eframe::egui::{Align, Button, Layout, TextEdit, Ui};
use egui_phosphor::regular as icons;

use super::actions::Action;
use crate::tools::trivy::{
    TrivyTool,
    domain::{bases::Base, tag::DEFAULT_TAG},
    texts::Texts,
};

const TAG_WIDTH: f32 = 90.0;
const MAX_TAG: usize = 60;

impl TrivyTool {
    pub(super) fn show_file_bar(&mut self, ui: &mut Ui, texts: &Texts, actions: &mut Vec<Action>) {
        ui.horizontal(|ui| {
            // Une seule fenêtre de choix, et un seul scan à la fois.
            let is_busy = self.picking.is_some()
                || self.exporting.is_some()
                || self.is_scanning
                || self.question.is_some();
            let can_pick = !is_busy && !self.is_on_network;
            for (icon, text, action) in [
                (icons::FILE, &texts.file, Action::PickFile),
                (icons::FOLDER, &texts.folder, Action::PickFolder),
            ] {
                let button = Button::new(format!("{icon} {text}"));
                if ui.add_enabled(can_pick, button).clicked() {
                    actions.push(action);
                }
            }
            let name = ui.weak(&texts.tag);
            let field = TextEdit::singleline(&mut self.tag)
                .hint_text(DEFAULT_TAG)
                .char_limit(MAX_TAG)
                .desired_width(TAG_WIDTH);
            ui.add(field)
                .labelled_by(name.id)
                .on_hover_text(&texts.tag_help);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                self.show_space(ui, texts, actions);
                let date = match self.space.base(Base::Vulnerabilities) {
                    Some(base) => {
                        let date = texts.date(base.updated_at);
                        texts.base_date.replace("{date}", &date)
                    }
                    None => texts.no_base.clone(),
                };
                ui.weak(date);
            });
        });
    }
}
