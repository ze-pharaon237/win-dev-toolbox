//! Une ligne de la liste : un fichier et son tag, avec ses nombres et ses boutons (RG-263, RG-266,
//! RG-268).

use eframe::egui::{
    Align, CursorIcon, Label, Layout, Rect, Response, RichText, Sense, StrokeKind, TextStyle, Ui,
    UiBuilder, WidgetInfo, WidgetText, accesskit::Role, pos2, text::LayoutJob, vec2,
};
use egui_phosphor::regular as icons;

use super::{ButtonPlace, Context, found_text, place_text};
use crate::{
    tools::trivy::{
        domain::{
            results::report::{Severity, Summary},
            scan::Failure,
            scan_list::{Entry, Level, Problem, Project, State},
        },
        texts::Texts,
        ui::{actions::Action, questions::Removal, severity_color},
    },
    ui::{
        components::buttons::icon_button,
        style,
        theme::{self, Color},
    },
};

/// Entre le bord du groupe et ce qu'il contient.
const PADDING: f32 = 16.0;
/// La place de l'icône d'état ou du triangle, et le décalage de ce qui est sous un titre.
pub const INDENT: f32 = 26.0;
const STATE_SIZE: f32 = 17.0;
/// Entre le bord du groupe et le fond de la ligne sous la souris.
const EDGE: f32 = 4.0;
const TAG_WIDTH: f32 = 72.0;
const COUNT_WIDTH: f32 = 44.0;
const FIXABLE_WIDTH: f32 = 60.0;
/// Pour « 2026-12-28 12:48 ».
const DATE_WIDTH: f32 = 108.0;
/// Trois boutons serrés, de 29 points chacun (RG-726).
const BUTTONS_WIDTH: f32 = 87.0;
/// « Ouvrir le dossier », que le titre d'un projet n'a pas (RG-650).
const FOLDER_WIDTH: f32 = 29.0;
const GAP: f32 = 8.0;
pub const LINE_HEIGHT: f32 = 40.0;
const RADIUS: u8 = 6;
/// À la place d'un zéro, pour que les autres nombres ressortent.
const NOTHING: &str = "·";
/// RG-724 : plus pâle qu'un texte discret.
const NOTHING_OPACITY: f32 = 0.5;

/// Où en est la ligne dans la série en cours.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Running {
    Waiting,
    Now,
}

/// Les mêmes largeurs pour les titres et toutes les lignes. Le fichier prend la place qui reste.
pub struct Columns {
    /// L'icône d'état d'une ligne, ou le triangle d'un titre.
    pub mark: f32,
    file: Rect,
    tag: Rect,
    counts: Rect,
    fixable: Rect,
    date: Rect,
    folder: Rect,
    pub buttons: Rect,
}

impl Columns {
    pub fn of(line: Rect, has_unknown: bool) -> Self {
        let line = line.shrink2(vec2(PADDING, 0.0));
        let mut right = line.right();
        let mut from_right = |width: f32| {
            let area =
                Rect::from_min_max(pos2(right - width, line.top()), pos2(right, line.bottom()));
            right -= width + GAP;
            area
        };
        let buttons = from_right(BUTTONS_WIDTH);
        let folder = from_right(FOLDER_WIDTH).translate(vec2(GAP, 0.0));
        let date = from_right(DATE_WIDTH);
        let fixable = from_right(FIXABLE_WIDTH);
        let severities = Severity::FROM_WORST.len() - usize::from(!has_unknown);
        let counts = from_right(COUNT_WIDTH * severities as f32);
        // RG-558 : le fichier d'abord. Il prend la place qui reste.
        let tag = from_right(TAG_WIDTH);
        let file = line
            .with_min_x(line.left() + INDENT)
            .with_max_x(tag.left() - GAP);
        Self {
            mark: line.left(),
            file,
            tag,
            counts,
            fixable,
            date,
            folder,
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
fn cell(ui: &mut Ui, area: Rect, text: impl Into<WidgetText>) -> Response {
    let layout = Layout::left_to_right(Align::Center);
    let builder = UiBuilder::new().max_rect(area).layout(layout);
    let label = Label::new(text).selectable(false).truncate();
    ui.new_child(builder).add(label)
}

/// RG-558 : sans la colonne « Inconnue » si elle ne sert pas.
fn severities(has_unknown: bool) -> impl Iterator<Item = Severity> {
    let all = Severity::FROM_WORST.into_iter();
    all.filter(move |&one| has_unknown || one != Severity::Unknown)
}

/// RG-725 : un fond léger sous la souris, et une bordure pour le clavier.
pub fn paint_background(ui: &Ui, area: Rect, response: &Response) {
    let area = area.shrink2(vec2(EDGE, 0.0));
    let visuals = ui.visuals();
    if response.contains_pointer() {
        let fill = visuals.widgets.inactive.weak_bg_fill;
        ui.painter().rect_filled(area, RADIUS, fill);
    }
    if response.has_focus() {
        let stroke = visuals.widgets.active.bg_stroke;
        ui.painter()
            .rect_stroke(area, RADIUS, stroke, StrokeKind::Inside);
    }
}

/// RG-724 : l'icône pleine d'un état, avec son nom au survol et pour un lecteur d'écran.
pub fn state_icon(icon: &str, color: Color) -> RichText {
    let icon = RichText::new(icon).family(style::filled_icons());
    icon.size(STATE_SIZE).color(color)
}

pub fn show_titles(ui: &mut Ui, texts: &Texts, has_unknown: bool) {
    let height = ui.text_style_height(&TextStyle::Small);
    let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let columns = Columns::of(line, has_unknown);
    let title = |text: &str| RichText::new(text).weak().small();
    cell(ui, columns.file, title(&texts.file_column));
    cell(ui, columns.tag, title(&texts.tag));
    for severity in severities(has_unknown) {
        let text = title(texts.severity_column(severity));
        // Le nom entier : la colonne n'a que son début.
        cell(ui, columns.count(severity), text).on_hover_text(texts.severity_name(severity));
    }
    cell(ui, columns.fixable, title(&texts.fixable_column)).on_hover_text(&texts.fixable_help);
    cell(ui, columns.date, title(&texts.date_column));
}

/// L'icône d'un état, son nom et sa couleur, comme dans le tableau « État d'une ligne » de la fiche.
pub fn state<'a>(ui: &Ui, texts: &'a Texts, state: State) -> (&'static str, &'a str, Color) {
    let visuals = ui.visuals();
    match state {
        State::Found(severity) => {
            let color = severity_color::color(ui, severity);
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
    }
}

pub fn show(
    ui: &mut Ui,
    context: &Context<'_>,
    project: &Project<'_>,
    entry: &Entry,
    running: Option<Running>,
    actions: &mut Vec<Action>,
) {
    let &Context {
        texts,
        search,
        can_change,
        has_unknown,
        preserved,
        now,
    } = context;
    let is_in_group = matches!(project.level, Level::InGroup | Level::GroupRoot);
    // RG-562, RG-654 : sans titre au-dessus, cette ligne nomme aussi son projet.
    let names_project = !project.has_title();
    let note = note(ui, texts, entry, preserved).filter(|_| running.is_none());
    // RG-725 : un cran de plus sous chaque titre.
    let level = usize::from(is_in_group) + usize::from(!names_project);
    let hidden = if names_project {
        0
    } else {
        project.folders.len()
    };
    let indent = level as f32 * INDENT;
    let width = ui.available_width();
    let line = Rect::from_min_size(ui.cursor().min, vec2(width, LINE_HEIGHT));
    let room = Columns::of(line, has_unknown).file.width() - indent;
    // RG-727 : à côté du fichier si la place le permet, sinon dessous.
    let is_note_below = note.as_ref().is_some_and(|(text, _)| {
        let whole = place_text::whole(ui, search, project, entry, hidden);
        job_width(ui, whole) + text_width(ui, text, TextStyle::Small) > room
    });
    let note_height = ui.text_style_height(&TextStyle::Small) + 4.0;
    let height = LINE_HEIGHT + if is_note_below { note_height } else { 0.0 };
    let size = vec2(ui.available_width(), height);
    let (area, response) = ui.allocate_exact_size(size, Sense::click());
    let file = entry.file_name();
    let name = format!("{}:{} {file}", project.name, entry.tag);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &name));
    let is_readable = (entry.result.as_ref()).is_some_and(|result| !result.is_unreadable);
    // RG-559
    let response = if is_readable {
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    };
    if response.clicked() && is_readable {
        actions.push(Action::OpenResult(entry.id));
    }
    // Seules les lignes visibles sont dessinées.
    if !ui.is_rect_visible(area) {
        return;
    }
    paint_background(ui, area, &response);
    let is_under_mouse = response.contains_pointer();

    let line = Rect::from_min_size(area.min, vec2(area.width(), LINE_HEIGHT));
    let mut columns = Columns::of(line, has_unknown);
    columns.mark += indent;
    columns.file.min.x += indent;
    let (icon, word, color) = match running {
        Some(Running::Waiting) => (
            icons::HOURGLASS,
            &*texts.waiting,
            ui.visuals().hyperlink_color,
        ),
        Some(Running::Now) => (
            icons::MAGNIFYING_GLASS,
            &*texts.running,
            ui.visuals().hyperlink_color,
        ),
        None => state(ui, texts, entry.state()),
    };
    let mark = line
        .with_min_x(columns.mark)
        .with_max_x(columns.file.left());
    let mark = cell(ui, mark, state_icon(icon, color)).on_hover_text(word);
    mark.widget_info(|| WidgetInfo::labeled(Role::Label, true, word));
    let beside = note.as_ref().filter(|_| !is_note_below);
    show_place(ui, context, columns.file, (project, entry), hidden, beside);
    let found = search.map(|search| search.found_in(&entry.tag));
    let font = TextStyle::Body.resolve(ui.style());
    let color = ui.visuals().weak_text_color();
    let tag = found_text::job(ui, &entry.tag, font, color, &found.unwrap_or_default());
    cell(ui, columns.tag, tag);
    let summary = entry.result.as_ref().map(|result| &result.summary);
    match (running, entry.state(), summary) {
        (None, State::Found(_), Some(summary)) => {
            show_counts(ui, &columns, summary, has_unknown);
        }
        _ => {
            let wide = columns.counts.union(columns.fixable);
            cell(ui, wide, RichText::new(word).color(color));
        }
    }
    if let Some(result) = &entry.result {
        let date = texts.age(result.scanned_at, now);
        cell(ui, columns.date, RichText::new(date).weak().small());
    }
    if let Some((text, color)) = note.filter(|_| is_note_below) {
        // Rapprochée de sa ligne, qui a une grande marge.
        let line = line.translate(vec2(0.0, -7.0));
        let left = pos2(columns.file.left(), line.bottom());
        let area = Rect::from_min_max(left, pos2(area.right(), area.bottom()));
        cell(ui, area, RichText::new(text).small().color(color));
    }
    // RG-651 : même pendant un scan, et sans copie.
    let place = |area| ButtonPlace {
        area,
        is_under_mouse,
    };
    if show_folder_button(ui, texts, &place(columns.folder), &name) {
        actions.push(Action::OpenFolder(entry.id));
    }
    super::show_buttons(
        ui,
        texts,
        &place(columns.buttons),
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

/// RG-650
fn show_folder_button(ui: &mut Ui, texts: &Texts, place: &ButtonPlace, name: &str) -> bool {
    let ui = &mut place.prepare(ui);
    let text = &texts.open_folder;
    icon_button::show(ui, icons::FOLDER_OPEN, text, Some(name), true)
}

fn text_width(ui: &Ui, text: &str, style: TextStyle) -> f32 {
    let (font, color) = (style.resolve(ui.style()), ui.visuals().text_color());
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, color);
    galley.size().x + GAP
}

fn job_width(ui: &Ui, job: LayoutJob) -> f32 {
    ui.painter().layout_job(job).size().x + GAP
}

/// RG-562, RG-727 : « dossier / module / fichier », sa taille s'il est seul, et sa note. Si la place manque,
/// la taille disparaît, puis le premier dossier.
fn show_place(
    ui: &mut Ui,
    context: &Context<'_>,
    area: Rect,
    (project, entry): (&Project<'_>, &Entry),
    hidden: usize,
    note: Option<&(String, Color)>,
) {
    let size = context.texts.size(entry.bytes());
    let size_width = text_width(ui, &size, TextStyle::Small);
    let note_width = note.map_or(0.0, |(text, _)| text_width(ui, text, TextStyle::Small));
    let place = |first| place_text::whole(ui, context.search, project, entry, first);
    let whole = place(hidden);
    let whole_width = job_width(ui, whole.clone());
    let room = area.width();
    let shows_size = hidden == 0 && whole_width + size_width + note_width <= room;
    let job = if whole_width <= room {
        whole
    } else {
        place(project.folders.len().saturating_sub(1).max(hidden))
    };
    let place_width = job_width(ui, job.clone()).min(room);

    let mut left = area.left();
    let mut next = |width: f32| {
        let area = area.with_min_x(left).with_max_x(left + width - GAP / 2.0);
        left += width;
        area
    };
    let path = entry.file.display().to_string();
    cell(ui, next(place_width), job).on_hover_text(path);
    if shows_size {
        cell(ui, next(size_width), RichText::new(size).weak().small());
    }
    if let Some((text, color)) = note {
        let text = RichText::new(text).small().color(*color);
        cell(ui, next(note_width), text);
    }
}

fn show_counts(ui: &mut Ui, columns: &Columns, summary: &Summary, has_unknown: bool) {
    for severity in severities(has_unknown) {
        let text = match summary.count(severity) {
            0 => {
                let color = ui.visuals().weak_text_color();
                RichText::new(NOTHING).color(color.gamma_multiply(NOTHING_OPACITY))
            }
            count => severity_color::colored(ui, severity, count.to_string()),
        };
        cell(ui, columns.count(severity), text);
    }
    let text = format!("{}/{}", summary.fixable, summary.total());
    cell(ui, columns.fixable, text);
}

/// À côté du fichier, ou sous la ligne : ce que les nombres ne disent pas (RG-254, RG-283, RG-288, RG-639).
fn note(ui: &Ui, texts: &Texts, entry: &Entry, preserved: u64) -> Option<(String, Color)> {
    let visuals = ui.visuals();
    let result = entry.result.as_ref();
    let mut notes = Vec::new();
    let mut color = visuals.weak_text_color();
    if result.is_some() && entry.copy.is_none() {
        notes.push(texts.no_copy.clone());
    }
    let summary = result.map(|result| &result.summary);
    if let Some(summary) = summary.filter(|summary| summary.is_incomplete()) {
        // Le mot « Incomplet » est déjà à la place des nombres.
        let missing = summary.missing();
        if entry.state() != State::Incomplete {
            notes.insert(0, texts.incomplete(missing));
        } else if missing > 0 {
            notes.insert(0, texts.libraries(missing));
        }
        color = visuals.warn_fg_color;
    }
    if let Some(Problem::Failed(failure)) = entry.problem {
        notes.insert(0, texts.reason(failure, preserved));
        color = visuals.error_fg_color;
    }
    (!notes.is_empty()).then(|| (notes.join(" · "), color))
}
