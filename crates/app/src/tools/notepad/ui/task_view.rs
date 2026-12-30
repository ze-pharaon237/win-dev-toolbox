//! La vue des tâches, à la place de la note (F-80, RG-373 à RG-376).

use std::collections::BTreeSet;

use eframe::egui::{
    Align, Align2, Button, CursorIcon, Key, Label, Layout, Modifiers, Rect, RichText, ScrollArea,
    Sense, Stroke, StrokeKind, Ui, WidgetInfo,
    accesskit::Role,
    text::{LayoutJob, TextWrapping},
    vec2,
};
use egui_phosphor::regular as icons;

use super::{actions::Action, formatted_text};
use crate::{
    tools::notepad::{
        domain::{
            editing::Editing,
            task_list::{self, Row},
        },
        texts::Texts,
    },
    ui::style,
};

const ROW: f32 = 28.0;
const BOX: f32 = 16.0;
const INDENT: f32 = 12.0;
/// Une rangée ne montre que le début d'une très longue tâche.
const LONGEST: usize = 300;
const SEPARATOR: &str = " › ";

#[derive(Default)]
pub struct TaskView {
    /// RG-374
    shows_all: bool,
    /// RG-376 : cochées ici, elles restent visibles.
    kept: BTreeSet<usize>,
    /// Ce que `Ctrl` + `Z` peut défaire et `Ctrl` + `Y` refaire sans quitter la vue.
    done: usize,
    undone: usize,
    rows: Vec<Row>,
    /// Ce que `rows` montre : la version de la note, et `shows_all`.
    seen: Option<(u64, bool)>,
}

impl TaskView {
    pub fn show(
        &mut self,
        ui: &mut Ui,
        texts: &Texts,
        name: &str,
        editing: &mut Editing,
        actions: &mut Vec<Action>,
    ) {
        self.handle_keyboard(ui, editing, actions);
        ui.horizontal(|ui| {
            ui.label(RichText::new(texts.tasks_of(name)).size(style::SECTION_TITLE_SIZE));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button(&texts.back_to_note).clicked() {
                    actions.push(Action::ShowNote);
                }
                for (shows_all, text) in [(true, &texts.all_tasks), (false, &texts.tasks_to_do)] {
                    let button = Button::selectable(self.shows_all == shows_all, text);
                    if ui.add(button.frame_when_inactive(true)).clicked() {
                        self.shows_all = shows_all;
                    }
                }
            });
        });
        let seen = Some((editing.revision(), self.shows_all));
        if self.seen != seen {
            self.seen = seen;
            self.rows = task_list::rows(editing.text().lines(), self.shows_all, &self.kept);
        }
        if self.rows.is_empty() {
            ui.weak(&texts.no_task);
            return;
        }
        let mut toggled = None;
        ui.spacing_mut().item_spacing.y = 0.0;
        // Seules les rangées visibles sont dessinées.
        let list = ScrollArea::vertical().auto_shrink(false);
        list.show_rows(ui, ROW, self.rows.len(), |ui, range| {
            for row in &self.rows[range] {
                match row {
                    Row::Place(lines) => show_place(ui, texts, editing, lines),
                    Row::Task { line, is_done } => {
                        let (rect, _) =
                            ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::hover());
                        if show_box(ui, rect, editing, *line, *is_done) {
                            toggled = Some(*line);
                        }
                        if show_task(ui, rect, editing, *line) {
                            actions.push(Action::GoToTask(*line));
                        }
                    }
                }
            }
        });
        if let Some(line) = toggled {
            self.kept.insert(line);
            self.done += 1;
            self.undone = 0;
            editing.toggle_done(line);
        }
    }

    fn handle_keyboard(&mut self, ui: &Ui, editing: &mut Editing, actions: &mut Vec<Action>) {
        let pressed = |modifiers: Modifiers, key: Key| {
            ui.input_mut(|input| input.consume_key(modifiers, key))
        };
        if pressed(Modifiers::NONE, Key::Escape) {
            actions.push(Action::ShowNote);
        }
        // Pas plus loin que ce qui a été coché ici : le reste ne se verrait pas.
        if pressed(Modifiers::COMMAND, Key::Z) && self.done > 0 {
            self.done -= 1;
            self.undone += 1;
            editing.undo();
        }
        if pressed(Modifiers::COMMAND, Key::Y) && self.undone > 0 {
            self.undone -= 1;
            self.done += 1;
            editing.redo();
        }
    }
}

/// RG-374 : où se trouvent les tâches qui suivent.
fn show_place(ui: &mut Ui, texts: &Texts, editing: &Editing, lines: &[usize]) {
    let names = lines.iter().map(|line| {
        let text = editing.text().line(*line).text();
        if text.is_empty() {
            texts.empty_title.clone()
        } else {
            text.chars().take(LONGEST).collect()
        }
    });
    let place = names.collect::<Vec<String>>().join(SEPARATOR);
    let place = if lines.is_empty() {
        texts.out_of_accordions.clone()
    } else {
        place
    };
    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), ROW),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.set_min_height(ROW);
            ui.add(Label::new(RichText::new(place).weak()).truncate());
        },
    );
}

/// RG-376 : la case, avec la même zone que dans la note (RG-392).
fn show_box(ui: &Ui, row: Rect, editing: &Editing, line: usize, is_done: bool) -> bool {
    let zone = Rect::from_min_size(row.min + vec2(INDENT, 0.0), vec2(ROW, ROW));
    let response = ui.interact(zone, ui.scope_id().with(("task_box", line)), Sense::click());
    let name = editing.text().line(line).text();
    response.widget_info(|| WidgetInfo::selected(Role::CheckBox, true, is_done, name));
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    let visuals = ui.visuals();
    let place = Rect::from_center_size(zone.center(), vec2(BOX, BOX));
    if is_done {
        ui.painter()
            .rect_filled(place, 4.0, visuals.selection.bg_fill);
        ui.painter().text(
            place.center(),
            Align2::CENTER_CENTER,
            icons::CHECK,
            eframe::egui::FontId::proportional(BOX - 3.0),
            visuals.selection.stroke.color,
        );
    } else {
        let color = if response.hovered() {
            visuals.strong_text_color()
        } else {
            visuals.weak_text_color()
        };
        let edge = Stroke::new(1.5, color);
        ui.painter()
            .rect_stroke(place, 4.0, edge, StrokeKind::Inside);
    }
    response.clicked()
}

/// RG-375 : le reste de la rangée mène à la tâche.
fn show_task(ui: &Ui, row: Rect, editing: &Editing, at: usize) -> bool {
    let line = editing.text().line(at);
    let text = line.text();
    let end = text.char_indices().nth(LONGEST);
    let end = end.map_or(text.len(), |(end, _)| end);
    let mut job = LayoutJob::default();
    for (part, wanted) in line.runs_in(0..end) {
        let format = formatted_text::line_format(ui.visuals(), line.kind(), wanted);
        job.append(&text[part], 0.0, format);
    }
    let zone = row.with_min_x(row.left() + INDENT + ROW);
    job.wrap = TextWrapping::truncate_at_width(zone.width());
    let galley = ui.fonts_mut(|fonts| fonts.layout_job(job));
    let id = ui.scope_id().with(("task", at));
    let response = ui.interact(zone, id, Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, galley.text()));
    let place = Align2::LEFT_CENTER.align_size_within_rect(galley.size(), zone);
    let color = ui.visuals().text_color();
    ui.painter().galley(place.min, galley.clone(), color);
    response.on_hover_cursor(CursorIcon::PointingHand).clicked()
}
