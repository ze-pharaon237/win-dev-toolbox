//! « Fichiers copiés » et « Résultats » dans l'espace occupé, du plus lourd au plus léger (RG-287,
//! RG-294).

use eframe::egui::{Align, Button, Label, Layout, RichText, ScrollArea, Ui};
use egui_phosphor::regular as icons;

use crate::ui::components::buttons::icon_button::Look;
use crate::{
    tools::trivy::{
        TrivyTool,
        domain::scan_list::{Entry, EntryId},
        texts::Texts,
        ui::{
            actions::{Action, Location},
            questions::{Question, Removal, What},
        },
    },
    ui::components::buttons::icon_button,
};

/// Au-delà, la liste défile.
const MAX_HEIGHT: f32 = 150.0;
const LINE_HEIGHT: f32 = 26.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kept {
    Copies,
    Results,
}

/// Une ligne, préparée pour l'affichage.
struct Line {
    id: EntryId,
    name: String,
    bytes: u64,
}

impl Kept {
    fn bytes(self, entry: &Entry) -> Option<u64> {
        match self {
            Self::Copies => entry.copy.as_ref().map(|copy| copy.bytes),
            Self::Results => entry.result.as_ref().map(|result| result.bytes),
        }
    }

    /// RG-287 : supprimer un résultat retire sa ligne, copie comprise.
    fn removal(self, ids: Vec<EntryId>) -> Removal {
        match self {
            Self::Copies => Removal::Copies(ids),
            Self::Results => Removal::Lines(ids),
        }
    }
}

impl TrivyTool {
    pub(super) fn show_kept_files(
        &mut self,
        ui: &mut Ui,
        texts: &Texts,
        actions: &mut Vec<Action>,
    ) {
        for kept in [Kept::Copies, Kept::Results] {
            ui.separator();
            let lines = self.kept_lines(kept);
            self.show_kept(ui, texts, kept, &lines, actions);
        }
    }

    fn kept_lines(&self, kept: Kept) -> Vec<Line> {
        let Some(scans) = &self.scans else {
            return Vec::new();
        };
        let list = scans.list();
        let lines = list.entries().iter().filter_map(|entry| {
            Some(Line {
                id: entry.id,
                name: format!("{} · {}", entry.project_and_tag(), entry.file_name()),
                bytes: kept.bytes(entry)?,
            })
        });
        let mut lines: Vec<_> = lines.collect();
        lines.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.name.cmp(&b.name)));
        lines
    }

    fn show_kept(
        &mut self,
        ui: &mut Ui,
        texts: &Texts,
        kept: Kept,
        lines: &[Line],
        actions: &mut Vec<Action>,
    ) {
        let (name, help, location, what, mut is_open) = match kept {
            Kept::Copies => (
                &texts.copies,
                &texts.copies_help,
                Location::Copies,
                What::Copies,
                self.space.shows_copies,
            ),
            Kept::Results => (
                &texts.results,
                &texts.results_help,
                Location::Results,
                What::Results,
                self.space.shows_results,
            ),
        };
        let size = (!lines.is_empty()).then(|| lines.iter().map(|line| line.bytes).sum());
        let question = Question::Remove {
            removal: kept.removal(lines.iter().map(|line| line.id).collect()),
            what,
        };
        let wanted = [Action::OpenLocation(location), Action::Ask(question)];
        ui.push_id(name, |ui| {
            let show_name = |ui: &mut Ui| {
                let icon = if is_open {
                    icons::CARET_DOWN
                } else {
                    icons::CARET_RIGHT
                };
                // Un vrai bouton, pour la touche Tab et les lecteurs d'écran.
                let title = Button::new(format!("{icon} {name}")).frame_when_inactive(false);
                // À part : la marge nulle ne doit pas atteindre les boutons de droite (fix-0007).
                ui.scope(|ui| {
                    ui.spacing_mut().button_padding.x = 0.0;
                    if ui.add(title).clicked() {
                        is_open = !is_open;
                    }
                });
            };
            self.show_item(ui, texts, show_name, size, wanted, actions);
            ui.add(Label::new(RichText::new(help).weak()).wrap());
            if !is_open {
                return;
            }
            let can_remove = self.can_change_list();
            let area = ScrollArea::vertical()
                .id_salt("lines")
                .max_height(MAX_HEIGHT);
            area.show_rows(ui, LINE_HEIGHT, lines.len(), |ui, rows| {
                for line in &lines[rows] {
                    let layout = Layout::right_to_left(Align::Center);
                    let size = eframe::egui::vec2(ui.available_width(), LINE_HEIGHT);
                    ui.allocate_ui_with_layout(size, layout, |ui| {
                        let block = format!("{name}, {}", line.name);
                        let text = &texts.common().delete;
                        if icon_button::styled(
                            ui,
                            icons::TRASH,
                            text,
                            Some(&block),
                            can_remove,
                            Look::ListRemoval,
                        ) {
                            actions.push(Action::Remove(kept.removal(vec![line.id])));
                        }
                        ui.label(texts.size(line.bytes));
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                            ui.add(Label::new(&line.name).truncate());
                        });
                    });
                }
            });
        });
        match kept {
            Kept::Copies => self.space.shows_copies = is_open,
            Kept::Results => self.space.shows_results = is_open,
        }
    }
}
