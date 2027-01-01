//! La barre du haut : choisir un fichier ou un dossier, le tag, l'espace occupé, et les actions sur toute
//! la liste (RG-240, RG-242, RG-247, RG-268, RG-286, RG-556, RG-658, RG-661).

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
/// Et aux trois boutons de la liste, en icônes avec un nombre.
const ICONS_WIDTH: f32 = 190.0;
const LEAST_SEARCH: f32 = 80.0;
const MOST_SEARCH: f32 = 220.0;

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
                if self.has_lines() {
                    let left = ui.available_width() - SPACE_WIDTH - ICONS_WIDTH;
                    let width = left.clamp(LEAST_SEARCH, MOST_SEARCH);
                    ui.add_enabled_ui(self.question.is_none(), |ui| {
                        self.list_search.show(ui, texts, width);
                    });
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    self.show_list_buttons(ui, texts, actions);
                    self.show_space(ui, texts, actions);
                });
            });
        });
    }

    fn has_lines(&self) -> bool {
        let scans = self.scans.as_ref();
        scans.is_some_and(|scans| !scans.list().entries().is_empty())
    }

    /// Les trois en toutes lettres, ou les trois en icônes si la place manque.
    fn show_list_buttons(&self, ui: &mut Ui, texts: &Texts, actions: &mut Vec<Action>) {
        let Some(scans) = self.scans.as_ref().filter(|_| self.has_lines()) else {
            return;
        };
        // RG-661 : pendant une recherche, seulement les lignes affichées, avec leur nombre.
        let search = self.list_search.search();
        let all: Vec<EntryId> = scans.list().shown(search.as_ref());
        let count = search.map(|_| format!(" ({})", all.len()));
        let (what, count) = match count {
            Some(count) => (What::Shown, count),
            None => (What::Everything, String::new()),
        };
        let question = Question::Remove {
            removal: Removal::Lines(all.clone()),
            what,
        };
        let can_change = self.can_change_list() && !all.is_empty();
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
        let widths = buttons
            .iter()
            .map(|(icon, text, _)| text_button::width(ui, &format!("{icon} {text}{count}")));
        let is_wide = widths.sum::<f32>() + SPACE_WIDTH <= ui.available_width();
        for (icon, text, action) in buttons {
            let is_clicked = if is_wide {
                let button = Button::new(format!("{icon} {text}{count}"));
                ui.add_enabled(can_change, button).clicked()
            } else {
                let (icon, text) = (format!("{icon}{count}"), format!("{text}{count}"));
                icon_button::show(ui, &icon, &text, None, can_change)
            };
            if is_clicked {
                actions.push(action);
            }
        }
    }
}
