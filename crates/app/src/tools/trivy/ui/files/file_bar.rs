//! La barre du haut : choisir un fichier ou un dossier, le tag, l'espace occupé, et les actions sur toute
//! la liste (RG-240, RG-242, RG-247, RG-268, RG-286, RG-556).

use eframe::egui::{Align, Button, Layout, TextEdit, Ui};
use egui_phosphor::regular as icons;

use crate::{
    tools::trivy::{
        TrivyTool,
        domain::{files::tag::DEFAULT_TAG, scan_list::EntryId},
        texts::Texts,
        ui::{
            actions::Action,
            questions::{Question, Removal, What},
        },
    },
    ui::components::{
        buttons::{icon_button, text_button},
        card,
    },
};

const TAG_WIDTH: f32 = 90.0;
const MAX_TAG: usize = 60;
/// Ce qu'il faut laisser au bouton de l'espace occupé.
const SPACE_WIDTH: f32 = 210.0;

impl TrivyTool {
    pub(in crate::tools::trivy::ui) fn show_file_bar(
        &mut self,
        ui: &mut Ui,
        texts: &Texts,
        actions: &mut Vec<Action>,
    ) {
        card::bar(ui, |ui| {
            ui.horizontal(|ui| {
                // Une seule fenêtre de choix, et un seul scan à la fois.
                let is_busy = self.picking.is_some()
                    || self.exporting.is_some()
                    || self.is_busy()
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
                    self.show_list_buttons(ui, texts, actions);
                    self.show_space(ui, texts, actions);
                });
            });
        });
    }

    /// Les trois en toutes lettres, ou les trois en icônes si la place manque.
    fn show_list_buttons(&self, ui: &mut Ui, texts: &Texts, actions: &mut Vec<Action>) {
        let all: Vec<EntryId> = match &self.scans {
            Some(scans) => scans.list().entries().iter().map(|one| one.id).collect(),
            None => Vec::new(),
        };
        if all.is_empty() {
            return;
        }
        let question = Question::Remove {
            removal: Removal::Lines(all.clone()),
            what: What::Everything,
        };
        // De droite à gauche.
        let buttons = [
            (icons::TRASH, &texts.remove_all, Action::Ask(question)),
            (
                icons::DOWNLOAD_SIMPLE,
                &texts.update_all,
                Action::Update(all.clone()),
            ),
            (
                icons::ARROWS_CLOCKWISE,
                &texts.rescan_all,
                Action::Rescan(all),
            ),
        ];
        let can_change = self.can_change_list();
        let widths = buttons
            .iter()
            .map(|(icon, text, _)| text_button::width(ui, &format!("{icon} {text}")));
        let is_wide = widths.sum::<f32>() + SPACE_WIDTH <= ui.available_width();
        for (icon, text, action) in buttons {
            let is_clicked = if is_wide {
                let button = Button::new(format!("{icon} {text}"));
                ui.add_enabled(can_change, button).clicked()
            } else {
                icon_button::show(ui, icon, text, None, can_change)
            };
            if is_clicked {
                actions.push(action);
            }
        }
    }
}
