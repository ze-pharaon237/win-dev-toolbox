//! La barre du haut : choisir un fichier ou un dossier, le tag, l'espace occupé, et les actions sur toute
//! la liste (RG-240, RG-242, RG-247, RG-268, RG-286, RG-658, RG-661, RG-722).

use eframe::egui::{Button, TextEdit, Ui, WidgetInfo, accesskit::Role};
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
        buttons::{
            icon_button::{self, Look},
            text_button,
        },
        line_field,
        sides::{self, Side},
        top_bar,
    },
};

const TAG_WIDTH: f32 = 90.0;
const MAX_TAG: usize = 60;
/// Ce que les trois actions laissent à l'espace occupé et à la recherche pour garder leur texte.
const OTHERS_WIDTH: f32 = 400.0;

impl TrivyTool {
    pub(in crate::tools::trivy::ui) fn show_file_bar(
        &mut self,
        ui: &mut Ui,
        texts: &Texts,
        actions: &mut Vec<Action>,
    ) {
        top_bar::show(ui, |ui| {
            top_bar::line(ui, |ui| {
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
                top_bar::separator(ui);
                let name = ui.weak(icons::TAG).on_hover_text(&texts.tag);
                name.widget_info(|| WidgetInfo::labeled(Role::Label, true, &texts.tag));
                let field = TextEdit::singleline(&mut self.tag)
                    .hint_text(DEFAULT_TAG)
                    .char_limit(MAX_TAG)
                    .desired_width(TAG_WIDTH);
                top_bar::field(ui, |ui| line_field::add(ui, field))
                    .labelled_by(name.id)
                    .on_hover_text(&texts.tag_help);
                top_bar::separator(ui);
                let (has_lines, room) = (self.has_lines(), ui.available_width());
                sides::show(ui, |ui, side| match side {
                    Side::Left if has_lines => self.show_list_search(ui, texts),
                    Side::Left => {}
                    Side::Right => {
                        if has_lines {
                            top_bar::separator(ui);
                        }
                        self.show_space(ui, texts, actions);
                        if has_lines {
                            top_bar::separator(ui);
                            self.show_list_buttons(ui, room, texts, actions);
                        }
                    }
                });
            });
        });
    }

    fn show_list_search(&mut self, ui: &mut Ui, texts: &Texts) {
        ui.weak(icons::MAGNIFYING_GLASS);
        ui.add_enabled_ui(self.question.is_none(), |ui| {
            let width = ui.available_width();
            top_bar::field(ui, |ui| self.list_search.show(ui, texts, width));
        });
    }

    fn has_lines(&self) -> bool {
        let scans = self.scans.as_ref();
        scans.is_some_and(|scans| !scans.list().entries().is_empty())
    }

    /// Les trois en toutes lettres, ou les trois en icônes si la place manque. `room` est celle qu'ils
    /// partagent avec la recherche et l'espace occupé.
    fn show_list_buttons(&self, ui: &mut Ui, room: f32, texts: &Texts, actions: &mut Vec<Action>) {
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
        let buttons = [
            (
                icons::ARROWS_CLOCKWISE,
                &texts.rescan_all,
                Action::Rescan(all.clone()),
            ),
            (
                icons::DOWNLOAD_SIMPLE,
                &texts.update_all,
                Action::Update(all),
            ),
            (icons::TRASH, &texts.remove_all, Action::Ask(question)),
        ];
        let widths = buttons
            .iter()
            .map(|(icon, text, _)| text_button::width(ui, &format!("{icon} {text}{count}")));
        let is_wide = widths.sum::<f32>() + OTHERS_WIDTH <= room;
        for (icon, text, action) in buttons {
            let is_clicked = if is_wide {
                let text = format!("{icon} {text}{count}");
                let button = if icon == icons::TRASH {
                    text_button::removal(ui, text)
                } else {
                    Button::new(text)
                };
                ui.add_enabled(can_change, button).clicked()
            } else {
                let look = if icon == icons::TRASH {
                    Look::Removal
                } else {
                    Look::Bright
                };
                let (icon, text) = (format!("{icon}{count}"), format!("{text}{count}"));
                icon_button::styled(ui, &icon, &text, None, can_change, look)
            };
            if is_clicked {
                actions.push(action);
            }
        }
    }
}
