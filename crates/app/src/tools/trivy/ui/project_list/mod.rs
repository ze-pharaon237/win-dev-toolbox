//! La liste des scans, par projet et par tag (F-53, F-54, RG-262 à RG-264, RG-289).

use std::time::Duration;

use chrono::{DateTime, Utc};
use eframe::egui::{
    Align, CornerRadius, CursorIcon, Label, Layout, Rect, RichText, Sense, StrokeKind, Ui,
    UiBuilder, WidgetInfo, accesskit::Role, vec2,
};
use egui_phosphor::regular as icons;

use super::{
    actions::Action,
    questions::{Question, Removal, What},
};
use crate::{
    core::i18n::GapTexts,
    tools::trivy::{
        TrivyTool,
        domain::{
            results::report::Severity,
            scan_list::{Entry, EntryId, Project},
        },
        texts::Texts,
    },
    ui::{
        components::{buttons::icon_button, card},
        style,
    },
};
use scan_row::{Columns, Running};

pub mod scan_row;

const PROJECT_HEIGHT: f32 = 40.0;
const CARD_GAP: f32 = 10.0;
/// À gauche et à droite de l'icône d'un bouton.
const BUTTON_PADDING: f32 = 8.0;

impl TrivyTool {
    /// Rien ne change dans la liste pendant un scan ou une suppression (RG-09, RG-280).
    pub(super) fn can_change_list(&self) -> bool {
        !self.is_busy() && self.cleaning.is_none() && self.question.is_none()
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
        // RG-558
        let mut results = list.entries().iter().flat_map(|entry| &entry.result);
        let has_unknown = results.any(|one| one.summary.count(Severity::Unknown) > 0);
        scan_row::show_titles(ui, texts, has_unknown);
        let now = Utc::now();
        refresh_ages(ui, list.entries(), now);
        ui.spacing_mut().item_spacing.y = CARD_GAP;
        for project in list.projects() {
            // RG-562, sauf si seul son chemin le distingue d'un autre (RG-264).
            let is_alone = project.entries.len() == 1 && !project.has_twin;
            let is_open = is_alone || !list.is_collapsed(project.module);
            // RG-516
            card::frame(ui).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.set_width(ui.available_width());
                if !is_alone {
                    show_project(ui, texts, &project, is_open, can_change, actions);
                }
                for entry in project.entries.iter().filter(|_| is_open) {
                    let context = scan_row::Context {
                        texts,
                        project: &project,
                        is_alone,
                        has_unknown,
                        running: self.running(entry.id),
                        can_change,
                        preserved: self.settings.free_space(),
                        now,
                    };
                    scan_row::show(ui, &context, entry, actions);
                }
            });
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
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, is_open, &label));
    if response.clicked() {
        actions.push(Action::Toggle(project.module.to_owned()));
    }
    if !ui.is_rect_visible(line) {
        return;
    }
    let visuals = ui.visuals();
    // Le bas n'est arrondi que si la carte finit là.
    let radius = CornerRadius::same(style::CARD_RADIUS);
    let radius = if is_open {
        CornerRadius {
            sw: 0,
            se: 0,
            ..radius
        }
    } else {
        radius
    };
    ui.painter()
        .rect_filled(line, radius, visuals.faint_bg_color);
    if response.hovered() || response.has_focus() {
        let stroke = visuals.widgets.hovered.bg_stroke;
        ui.painter()
            .rect_stroke(line, radius, stroke, StrokeKind::Inside);
    }
    let columns = Columns::of(line, false);
    let layout = Layout::left_to_right(Align::Center);
    let texts_area = Rect::from_min_max(line.min, columns.buttons.left_bottom());
    let inside = texts_area.with_min_x(columns.caret);
    // « new_child » ne déplace pas la suite de la page, déjà placée sous la ligne.
    {
        let ui = &mut ui.new_child(UiBuilder::new().max_rect(inside).layout(layout));
        let caret = if is_open {
            icons::CARET_DOWN
        } else {
            icons::CARET_RIGHT
        };
        let mut show = |text: RichText| ui.add(Label::new(text).selectable(false).truncate());
        show(RichText::new(caret).weak());
        let name = RichText::new(project.folders.join(" / ")).family(style::bold());
        show(name).on_hover_text(&path);
        // L'état et la taille d'abord : trop long, c'est le chemin qui est coupé.
        let files = texts.files(project.entries.len());
        let details = format!("{files} · {}", texts.size(project.bytes()));
        show(RichText::new(details).weak().small());
        let (icon, state, color) = scan_row::state(ui, texts, project.state());
        let mut show = |text: RichText| ui.add(Label::new(text).selectable(false).truncate());
        show(RichText::new(format!("{icon} {state}")).color(color));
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
    ui.spacing_mut().button_padding.x = BUTTON_PADDING;
    let buttons = [
        (icons::ARROWS_CLOCKWISE, &texts.rescan),
        (icons::DOWNLOAD_SIMPLE, &texts.update),
        (icons::TRASH, &texts.common().delete),
    ];
    for (((icon, text), is_enabled), action) in buttons.into_iter().zip(are_enabled).zip(wanted) {
        if icon_button::show(ui, icon, text, Some(name), is_enabled) {
            actions.push(action);
        }
    }
}
