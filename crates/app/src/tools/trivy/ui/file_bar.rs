//! La première ligne : choisir un fichier, la date de la base et l'espace occupé (RG-240, RG-280,
//! RG-286).

use eframe::egui::{Align, Button, Layout, Ui};
use egui_phosphor::regular as icons;

use super::actions::Action;
use crate::tools::trivy::{TrivyTool, domain::bases::Base, texts::Texts};

impl TrivyTool {
    pub(super) fn show_file_bar(&mut self, ui: &mut Ui, texts: &Texts, actions: &mut Vec<Action>) {
        ui.horizontal(|ui| {
            // Une seule fenêtre de choix, et un seul scan à la fois.
            let is_busy = self.picking.is_some() || self.is_scanning || self.question.is_some();
            let can_pick = !is_busy && !self.is_on_network;
            let button = Button::new(format!("{} {}", icons::FILE, texts.file));
            if ui.add_enabled(can_pick, button).clicked() {
                actions.push(Action::PickFile);
            }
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
