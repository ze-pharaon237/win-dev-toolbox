//! La liste des scans, par projet et par tag (F-53, F-54, RG-262 à RG-264, RG-289).

use std::time::Duration;

use chrono::{DateTime, Utc};
use eframe::egui::{
    Align, Button, Label, Layout, Rect, RichText, Sense, StrokeKind, Ui, UiBuilder, WidgetInfo,
    accesskit::Role, vec2,
};
use egui_phosphor::regular as icons;

use super::{
    actions::Action,
    questions::{Question, Removal, What},
    scan_row::{self, Columns, Running},
};
use crate::{
    core::i18n::GapTexts,
    tools::trivy::{
        TrivyTool,
        domain::scan_list::{Entry, EntryId, Project},
        texts::Texts,
    },
    ui::components::icon_button,
};

const PROJECT_HEIGHT: f32 = 32.0;
const RADIUS: u8 = 6;

impl TrivyTool {
    /// Rien ne change dans la liste pendant un scan ou une suppression (RG-09, RG-280).
    pub(super) fn can_change_list(&self) -> bool {
        !self.is_scanning && self.cleaning.is_none() && self.question.is_none()
    }

    pub(super) fn show_project_list(&self, ui: &mut Ui, texts: &Texts, actions: &mut Vec<Action>) {
        let Some(scans) = &self.scans else {
            ui.weak(&texts.empty_page);
            return;
        };
        let list = scans.list();
        if list.entries().is_empty() {
            let is_choosing = self.choice.is_some() || self.searching.is_some();
            if !self.is_on_network && !is_choosing {
                ui.weak(&texts.empty_page);
            }
            return;
        }
        let can_change = self.can_change_list();
        let all: Vec<EntryId> = list.entries().iter().map(|entry| entry.id).collect();
        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let mut button = |icon: &str, text: &str, action: Action| {
                    let button = Button::new(format!("{icon} {text}"));
                    if ui.add_enabled(can_change, button).clicked() {
                        actions.push(action);
                    }
                };
                // De droite à gauche.
                let question = Question::Remove {
                    removal: Removal::Lines(all.clone()),
                    what: What::Everything,
                };
                button(icons::TRASH, &texts.remove_all, Action::Ask(question));
                let update = Action::Update(all.clone());
                button(icons::DOWNLOAD_SIMPLE, &texts.update_all, update);
                button(
                    icons::ARROWS_CLOCKWISE,
                    &texts.rescan_all,
                    Action::Rescan(all.clone()),
                );
            });
        });
        scan_row::show_titles(ui, texts);
        let now = Utc::now();
        refresh_ages(ui, list.entries(), now);
        for project in list.projects() {
            let is_open = !list.is_collapsed(project.module);
            show_project(ui, texts, &project, is_open, can_change, actions);
            if !is_open {
                continue;
            }
            for entry in &project.entries {
                let context = scan_row::Context {
                    texts,
                    project: &project.name,
                    running: self.running(entry.id),
                    can_change,
                    preserved: self.settings.free_space(),
                    now,
                };
                scan_row::show(ui, &context, entry, actions);
            }
        }
    }

    /// Où en est cette ligne dans la série en cours.
    fn running(&self, id: EntryId) -> Option<Running> {
        let followed = self.followed.as_ref().filter(|_| self.is_scanning)?;
        let rank = followed.ids.iter().position(|&other| other == id)?;
        let current = followed.live.current();
        match rank.cmp(&current) {
            std::cmp::Ordering::Less => None,
            std::cmp::Ordering::Equal => Some(Running::Now),
            std::cmp::Ordering::Greater => Some(Running::Waiting),
        }
    }
}

/// RG-306 : « il y a 5 min » reste vrai sans que je touche à la souris.
fn refresh_ages(ui: &Ui, entries: &[Entry], now: DateTime<Utc>) {
    if ui.input(|input| input.viewport().minimized == Some(true)) {
        return;
    }
    let results = entries.iter().filter_map(|entry| entry.result.as_ref());
    let changes = results.filter_map(|result| {
        GapTexts::age_changes_in(result.scanned_at.timestamp(), now.timestamp())
    });
    if let Some(next) = changes.min() {
        ui.ctx().request_repaint_after(Duration::from_secs(next));
    }
}

/// Un clic n'importe où sur la ligne, hors des boutons, replie ou déplie le projet.
fn show_project(
    ui: &mut Ui,
    texts: &Texts,
    project: &Project<'_>,
    is_open: bool,
    can_change: bool,
    actions: &mut Vec<Action>,
) {
    let size = vec2(ui.available_width(), PROJECT_HEIGHT);
    let (line, response) = ui.allocate_exact_size(size, Sense::click());
    // Deux projets du même nom ne se distinguent que par leur chemin.
    let path = project.module.display().to_string();
    let label = if project.has_twin {
        format!("{} {path}", project.name)
    } else {
        project.name.clone()
    };
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, is_open, &label));
    if response.clicked() {
        actions.push(Action::Toggle(project.module.to_owned()));
    }
    if !ui.is_rect_visible(line) {
        return;
    }
    let visuals = ui.visuals();
    ui.painter()
        .rect_filled(line, RADIUS, visuals.faint_bg_color);
    if response.hovered() || response.has_focus() {
        let stroke = visuals.widgets.hovered.bg_stroke;
        ui.painter()
            .rect_stroke(line, RADIUS, stroke, StrokeKind::Inside);
    }
    let columns = Columns::of(line);
    let layout = Layout::left_to_right(Align::Center);
    let texts_area = Rect::from_min_max(line.min, columns.buttons.left_bottom());
    let inside = texts_area.shrink2(vec2(8.0, 0.0));
    // « new_child » ne déplace pas la suite de la page, déjà placée sous la ligne.
    {
        let ui = &mut ui.new_child(UiBuilder::new().max_rect(inside).layout(layout));
        let caret = if is_open {
            icons::CARET_DOWN
        } else {
            icons::CARET_RIGHT
        };
        let mut show = |text: RichText| ui.add(Label::new(text).selectable(false).truncate());
        show(RichText::new(caret));
        show(RichText::new(&project.name).strong()).on_hover_text(&path);
        // L'état et la taille d'abord : trop long, c'est le chemin qui est coupé.
        show(RichText::new(format!("· {}", texts.size(project.bytes()))).weak());
        let (state, color) = scan_row::state(ui, texts, project.state());
        let mut show = |text: RichText| ui.add(Label::new(text).selectable(false).truncate());
        show(RichText::new(state).color(color));
        if project.has_twin {
            show(RichText::new(&path).weak().small()).on_hover_text(&path);
        }
    }
    let ids: Vec<EntryId> = project.entries.iter().map(|entry| entry.id).collect();
    let has_copy = project.entries.iter().any(|entry| entry.copy.is_some());
    let remove = Action::Ask(Question::Remove {
        removal: Removal::Lines(ids.clone()),
        what: What::Project(project.name.clone()),
    });
    show_buttons(
        ui,
        texts,
        columns.buttons,
        &label,
        [can_change && has_copy, can_change, can_change],
        [Action::Rescan(ids.clone()), Action::Update(ids), remove],
        actions,
    );
}

/// Les trois boutons d'un projet ou d'une ligne (RG-268) : rescanner, mettre à jour, supprimer.
pub fn show_buttons(
    ui: &mut Ui,
    texts: &Texts,
    area: Rect,
    name: &str,
    are_enabled: [bool; 3],
    wanted: [Action; 3],
    actions: &mut Vec<Action>,
) {
    let layout = Layout::left_to_right(Align::Center);
    let ui = &mut ui.new_child(UiBuilder::new().max_rect(area).layout(layout));
    ui.spacing_mut().item_spacing.x = 4.0;
    ui.spacing_mut().button_padding.x = 8.0;
    let buttons = [
        (icons::ARROWS_CLOCKWISE, &texts.rescan),
        (icons::DOWNLOAD_SIMPLE, &texts.update),
        (icons::TRASH, &texts.remove),
    ];
    for (((icon, text), is_enabled), action) in buttons.into_iter().zip(are_enabled).zip(wanted) {
        if icon_button::show(ui, icon, text, Some(name), is_enabled) {
            actions.push(action);
        }
    }
}
