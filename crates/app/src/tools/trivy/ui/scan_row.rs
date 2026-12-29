//! Une ligne de la liste : un fichier et son tag, avec ses nombres et ses boutons (RG-263, RG-266,
//! RG-268).

use chrono::{DateTime, Utc};
use eframe::egui::{
    Align, Label, Layout, Rect, RichText, Sense, StrokeKind, TextStyle, Ui, UiBuilder, WidgetInfo,
    accesskit::Role, pos2, vec2,
};
use egui_phosphor::regular as icons;

use super::{actions::Action, project_list, questions::Removal, vulnerability_list};
use crate::{
    tools::trivy::{
        domain::{
            report::{Severity, Summary},
            scan::Failure,
            scan_list::{Entry, Problem, State},
        },
        texts::Texts,
    },
    ui::theme::{self, Color},
};

const INDENT: f32 = 24.0;
const TAG_WIDTH: f32 = 90.0;
const COUNT_WIDTH: f32 = 44.0;
const FIXABLE_WIDTH: f32 = 60.0;
/// Pour « 2026-12-28 12:48 ».
const DATE_WIDTH: f32 = 124.0;
const BUTTONS_WIDTH: f32 = 112.0;
const GAP: f32 = 8.0;
const LINE_HEIGHT: f32 = 30.0;
const RADIUS: u8 = 6;
/// À la place d'un zéro, pour que les autres nombres ressortent.
const NOTHING: &str = "–";

/// Où en est la ligne dans la série en cours.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Running {
    Waiting,
    Now,
}

/// Les mêmes largeurs pour les titres et toutes les lignes. Le fichier prend la place qui reste.
pub struct Columns {
    tag: Rect,
    file: Rect,
    counts: Rect,
    fixable: Rect,
    date: Rect,
    pub buttons: Rect,
}

impl Columns {
    pub fn of(line: Rect) -> Self {
        let mut right = line.right();
        let mut from_right = |width: f32| {
            let area =
                Rect::from_min_max(pos2(right - width, line.top()), pos2(right, line.bottom()));
            right -= width + GAP;
            area
        };
        let buttons = from_right(BUTTONS_WIDTH);
        let date = from_right(DATE_WIDTH);
        let fixable = from_right(FIXABLE_WIDTH);
        let counts = from_right(COUNT_WIDTH * Severity::FROM_WORST.len() as f32);
        let left = line.left() + INDENT;
        let tag = Rect::from_min_size(pos2(left, line.top()), vec2(TAG_WIDTH, line.height()));
        let file = Rect::from_min_max(
            pos2(tag.right() + GAP, line.top()),
            pos2(counts.left() - GAP, line.bottom()),
        );
        Self {
            tag,
            file,
            counts,
            fixable,
            date,
            buttons,
        }
    }

    fn count(&self, severity: Severity) -> Rect {
        let left = self.counts.left() + COUNT_WIDTH * severity as usize as f32;
        Rect::from_min_size(
            pos2(left, self.counts.top()),
            vec2(COUNT_WIDTH, self.counts.height()),
        )
    }
}

/// Un texte coupé s'il dépasse, et entier au survol. Il laisse passer les clics vers sa ligne.
/// « new_child » ne déplace pas la suite de la page : la ligne suivante recouvrirait celle-ci.
fn cell(ui: &mut Ui, area: Rect, text: impl Into<RichText>) -> eframe::egui::Response {
    let layout = Layout::left_to_right(Align::Center);
    let builder = UiBuilder::new().max_rect(area).layout(layout);
    let label = Label::new(text.into()).selectable(false).truncate();
    ui.new_child(builder).add(label)
}

pub fn show_titles(ui: &mut Ui, texts: &Texts) {
    let height = ui.text_style_height(&TextStyle::Small);
    let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let columns = Columns::of(line);
    let title = |text: &str| RichText::new(text).weak().small();
    cell(ui, columns.tag, title(&texts.tag));
    cell(ui, columns.file, title(&texts.file_column));
    for severity in Severity::FROM_WORST {
        let text = title(texts.severity_column(severity));
        // Le nom entier : la colonne n'a que son début.
        cell(ui, columns.count(severity), text).on_hover_text(texts.severity_name(severity));
    }
    cell(ui, columns.fixable, title(&texts.fixable_column)).on_hover_text(&texts.fixable_help);
    cell(ui, columns.date, title(&texts.date_column));
}

/// Le nom d'un état et sa couleur, comme dans le tableau « État d'une ligne » de la fiche.
pub fn state(ui: &Ui, texts: &Texts, state: State) -> (String, Color) {
    let visuals = ui.visuals();
    let (icon, text, color) = match state {
        State::Found(severity) => {
            let color = vulnerability_list::color(ui, severity);
            (icons::SHIELD_WARNING, texts.severity_name(severity), color)
        }
        State::Clean => (icons::SHIELD_CHECK, &*texts.clean, theme::success(visuals)),
        State::NotAnalyzed => (icons::QUESTION, &*texts.not_analyzed, visuals.warn_fg_color),
        State::Incomplete => (
            icons::WARNING,
            &*texts.incomplete_state,
            visuals.warn_fg_color,
        ),
        State::ToRescan => (icons::X_CIRCLE, &*texts.to_rescan, visuals.error_fg_color),
        State::NoResult(Problem::Cancelled) => {
            let color = visuals.weak_text_color();
            (icons::PROHIBIT, &*texts.cancelled_state, color)
        }
        State::NoResult(Problem::Failed(Failure::FileUnreadable)) => {
            (icons::X_CIRCLE, &*texts.not_found, visuals.error_fg_color)
        }
        State::NoResult(_) => (icons::X_CIRCLE, &*texts.failed, visuals.error_fg_color),
    };
    (format!("{icon} {text}"), color)
}

/// Ce qui entoure une ligne.
pub struct Context<'a> {
    pub texts: &'a Texts,
    /// Le nom du projet, pour un lecteur d'écran.
    pub project: &'a str,
    pub running: Option<Running>,
    pub can_change: bool,
    /// RG-291 : l'espace à préserver, cité par un échec.
    pub preserved: u64,
    pub now: DateTime<Utc>,
}

pub fn show(ui: &mut Ui, context: &Context<'_>, entry: &Entry, actions: &mut Vec<Action>) {
    let &Context {
        texts,
        project,
        running,
        can_change,
        preserved,
        now,
    } = context;
    let note = note(ui, texts, entry, preserved).filter(|_| running.is_none());
    let note_height = ui.text_style_height(&TextStyle::Small) + 4.0;
    let height = LINE_HEIGHT + note.as_ref().map_or(0.0, |_| note_height);
    let size = vec2(ui.available_width(), height);
    let (area, response) = ui.allocate_exact_size(size, Sense::click());
    let file = entry.file_name();
    let name = format!("{project}:{} {file}", entry.tag);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &name));
    let is_readable = (entry.result.as_ref()).is_some_and(|result| !result.is_unreadable);
    if response.clicked() && is_readable {
        actions.push(Action::OpenResult(entry.id));
    }
    // Seules les lignes visibles sont dessinées.
    if !ui.is_rect_visible(area) {
        return;
    }
    if response.has_focus() || (response.hovered() && is_readable) {
        let visuals = ui.visuals();
        let stroke = visuals.widgets.hovered.bg_stroke;
        ui.painter()
            .rect_stroke(area, RADIUS, stroke, StrokeKind::Inside);
    }

    let line = Rect::from_min_size(area.min, vec2(area.width(), LINE_HEIGHT));
    let columns = Columns::of(line);
    cell(ui, columns.tag, &entry.tag);
    let path = entry.file.display().to_string();
    cell(ui, columns.file, file).on_hover_text(path);
    let summary = entry.result.as_ref().map(|result| &result.summary);
    match (running, entry.state(), summary) {
        (Some(running), ..) => {
            let (icon, text) = match running {
                Running::Waiting => (icons::HOURGLASS, &texts.waiting),
                Running::Now => (icons::MAGNIFYING_GLASS, &texts.running),
            };
            let color = ui.visuals().hyperlink_color;
            let text = RichText::new(format!("{icon} {text}")).color(color);
            cell(ui, columns.counts, text);
        }
        (None, State::Found(_), Some(summary)) => show_counts(ui, &columns, summary),
        (None, other, _) => {
            let (text, color) = state(ui, texts, other);
            let wide = columns.counts.union(columns.fixable);
            cell(ui, wide, RichText::new(text).color(color));
        }
    }
    if let Some(result) = &entry.result {
        let date = texts.age(result.scanned_at, now);
        cell(ui, columns.date, RichText::new(date).weak());
    }
    if let Some((text, color)) = note {
        let left = pos2(columns.tag.left(), line.bottom());
        let area = Rect::from_min_max(left, pos2(area.right(), area.bottom()));
        cell(ui, area, RichText::new(text).small().color(color));
    }
    project_list::show_buttons(
        ui,
        texts,
        columns.buttons,
        &name,
        [can_change && entry.copy.is_some(), can_change, can_change],
        [
            Action::Rescan(vec![entry.id]),
            Action::Update(vec![entry.id]),
            Action::Remove(Removal::Lines(vec![entry.id])),
        ],
        actions,
    );
}

fn show_counts(ui: &mut Ui, columns: &Columns, summary: &Summary) {
    for severity in Severity::FROM_WORST {
        let text = match summary.count(severity) {
            0 => RichText::new(NOTHING).weak(),
            count => vulnerability_list::colored(ui, severity, count.to_string()),
        };
        cell(ui, columns.count(severity), text);
    }
    let text = format!("{}/{}", summary.fixable, summary.total());
    cell(ui, columns.fixable, text);
}

/// Sous la ligne : ce que les nombres ne disent pas (RG-254, RG-283, RG-288).
fn note(ui: &Ui, texts: &Texts, entry: &Entry, preserved: u64) -> Option<(String, Color)> {
    let visuals = ui.visuals();
    let result = entry.result.as_ref();
    let mut notes = Vec::new();
    let mut color = visuals.weak_text_color();
    if result.is_some() && entry.copy.is_none() {
        notes.push(texts.no_copy.clone());
    }
    let incomplete = result.map_or(0, |result| result.summary.incomplete);
    if incomplete > 0 {
        notes.insert(0, texts.incomplete(incomplete));
        color = visuals.warn_fg_color;
    }
    if let Some(Problem::Failed(failure)) = entry.problem {
        notes.insert(0, texts.reason(failure, preserved));
        color = visuals.error_fg_color;
    }
    (!notes.is_empty()).then(|| (notes.join(" · "), color))
}
