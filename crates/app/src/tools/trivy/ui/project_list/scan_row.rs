//! Une ligne de la liste : un fichier et son tag, avec ses nombres et ses boutons (RG-263, RG-266,
//! RG-268).

use chrono::{DateTime, Utc};
use eframe::egui::{
    Align, CursorIcon, FontFamily, FontId, Label, Layout, Rect, Response, RichText, Sense,
    StrokeKind, TextStyle, Ui, UiBuilder, WidgetInfo, WidgetText,
    accesskit::Role,
    pos2,
    text::{LayoutJob, TextFormat},
    vec2,
};
use egui_phosphor::regular as icons;

use crate::{
    tools::trivy::{
        domain::{
            results::report::{Severity, Summary},
            scan::Failure,
            scan_list::{Entry, Problem, Project, State},
        },
        texts::Texts,
        ui::{actions::Action, project_list, questions::Removal, severity_color},
    },
    ui::{
        components::buttons::icon_button,
        style,
        theme::{self, Color},
    },
};

/// Entre le bord de la carte et ce qu'elle contient.
const PADDING: f32 = 12.0;
const INDENT: f32 = 24.0;
const TAG_WIDTH: f32 = 72.0;
const COUNT_WIDTH: f32 = 44.0;
const FIXABLE_WIDTH: f32 = 60.0;
/// Pour « 2026-12-28 12:48 ».
const DATE_WIDTH: f32 = 124.0;
const BUTTONS_WIDTH: f32 = 112.0;
/// « Ouvrir le dossier », que le titre d'un projet n'a pas (RG-650).
const FOLDER_WIDTH: f32 = 32.0;
const GAP: f32 = 8.0;
const LINE_HEIGHT: f32 = 38.0;
/// L'espace entre deux dossiers, et avant le fichier (RG-552).
const SLASH: &str = " / ";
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
    /// Le triangle d'un projet.
    pub caret: f32,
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
        let folder = from_right(FOLDER_WIDTH);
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
            caret: line.left(),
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

/// Ce qui entoure une ligne.
pub struct Context<'a> {
    pub texts: &'a Texts,
    pub project: &'a Project<'a>,
    /// RG-562 : cette ligne est toute la carte, et nomme donc aussi son projet.
    pub is_alone: bool,
    pub has_unknown: bool,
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
        is_alone,
        has_unknown,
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
    if !is_alone {
        let stroke = ui.visuals().window_stroke;
        // Dans cette ligne, et non à cheval sur celle du dessus : il cacherait le bas de sa bordure au
        // survol.
        ui.painter()
            .hline(area.x_range(), area.top() + stroke.width / 2.0, stroke);
    }
    if response.has_focus() || (response.hovered() && is_readable) {
        let visuals = ui.visuals();
        let stroke = visuals.widgets.hovered.bg_stroke;
        ui.painter()
            .rect_stroke(area, RADIUS, stroke, StrokeKind::Inside);
    }

    let line = Rect::from_min_size(area.min, vec2(area.width(), LINE_HEIGHT));
    let columns = Columns::of(line, has_unknown);
    if is_alone {
        show_place(ui, texts, columns.file, project, entry);
    } else {
        let color = ui.visuals().hyperlink_color;
        let path = entry.file.display().to_string();
        cell(ui, columns.file, RichText::new(file).color(color)).on_hover_text(path);
    }
    cell(ui, columns.tag, RichText::new(&entry.tag).weak());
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
        (None, State::Found(_), Some(summary)) => {
            show_counts(ui, &columns, summary, has_unknown);
        }
        (None, other, _) => {
            let (icon, text, color) = state(ui, texts, other);
            // RG-562 : sur une seule ligne, son icône est déjà à côté du nom.
            let text = if is_alone {
                text.to_owned()
            } else {
                format!("{icon} {text}")
            };
            let wide = columns.counts.union(columns.fixable);
            cell(ui, wide, RichText::new(text).color(color));
        }
    }
    if let Some(result) = &entry.result {
        let date = texts.age(result.scanned_at, now);
        cell(ui, columns.date, RichText::new(date).weak());
    }
    if let Some((text, color)) = note {
        // Rapprochée de sa ligne, qui a une grande marge.
        let line = line.translate(vec2(0.0, -6.0));
        let left = pos2(columns.file.left(), line.bottom());
        let area = Rect::from_min_max(left, pos2(area.right(), area.bottom()));
        cell(ui, area, RichText::new(text).small().color(color));
    }
    // RG-651 : même pendant un scan, et sans copie.
    if show_folder_button(ui, texts, columns.folder, &name) {
        actions.push(Action::OpenFolder(entry.id));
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

/// RG-650
fn show_folder_button(ui: &mut Ui, texts: &Texts, area: Rect, name: &str) -> bool {
    let layout = Layout::left_to_right(Align::Center);
    let ui = &mut ui.new_child(UiBuilder::new().max_rect(area).layout(layout));
    ui.spacing_mut().button_padding.x = project_list::BUTTON_PADDING;
    let text = &texts.open_folder;
    icon_button::show(ui, icons::FOLDER_OPEN, text, Some(name), true)
}

/// RG-562 : « dossier / module / fichier », sa taille et son état. Si la place manque, la taille et le nom
/// de la gravité disparaissent, puis le premier dossier. L'icône reste.
fn show_place(ui: &mut Ui, texts: &Texts, area: Rect, project: &Project<'_>, entry: &Entry) {
    let visuals = ui.visuals();
    let font = TextStyle::Body.resolve(ui.style());
    let small = TextStyle::Small.resolve(ui.style());
    let (icon, word, color) = state(ui, texts, entry.state());
    // Les autres états sont écrits à la place des nombres.
    let word = matches!(entry.state(), State::Found(_)).then(|| format!("{icon} {word}"));
    let size = texts.size(entry.bytes());
    let place = |folders: &[String]| {
        let mut job = LayoutJob::default();
        let mut add = |text: &str, family: FontFamily, color| {
            let font_id = FontId::new(font.size, family);
            job.append(text, 0.0, TextFormat::simple(font_id, color));
        };
        add(&folders.join(SLASH), style::bold(), visuals.text_color());
        add(SLASH, font.family.clone(), visuals.weak_text_color());
        let file = entry.file_name();
        add(&file, font.family.clone(), visuals.hyperlink_color);
        job
    };
    let width = |text: &str, font: &FontId| {
        let text = ui
            .painter()
            .layout_no_wrap(text.to_owned(), font.clone(), color);
        text.size().x + GAP
    };
    let job_width = |job: &LayoutJob| ui.painter().layout_job(job.clone()).size().x + GAP;

    let icon_width = width(icon, &font);
    let word_width = word.as_ref().map_or(icon_width, |word| width(word, &font));
    let size_width = width(&size, &small);
    let whole = place(&project.folders);
    let room = area.width();
    let whole_width = job_width(&whole);
    let shows_word = whole_width + word_width <= room;
    let shows_size = whole_width + word_width + size_width <= room;
    let job = if whole_width + icon_width <= room {
        whole
    } else {
        place(&project.folders[project.folders.len() - 1..])
    };
    let state_width = if shows_word { word_width } else { icon_width };
    let place_width = job_width(&job).min(room - state_width);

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
    let shown = word.filter(|_| shows_word);
    let shown = shown.unwrap_or_else(|| icon.to_owned());
    let (_, name, _) = state(ui, texts, entry.state());
    cell(ui, next(state_width), RichText::new(shown).color(color)).on_hover_text(name);
}

fn show_counts(ui: &mut Ui, columns: &Columns, summary: &Summary, has_unknown: bool) {
    for severity in severities(has_unknown) {
        let text = match summary.count(severity) {
            0 => RichText::new(NOTHING).weak(),
            count => severity_color::colored(ui, severity, count.to_string()),
        };
        cell(ui, columns.count(severity), text);
    }
    let text = format!("{}/{}", summary.fixable, summary.total());
    cell(ui, columns.fixable, text);
}

/// Sous la ligne : ce que les nombres ne disent pas (RG-254, RG-283, RG-288, RG-639).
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
        notes.insert(0, texts.incomplete(summary.missing()));
        color = visuals.warn_fg_color;
    }
    if let Some(Problem::Failed(failure)) = entry.problem {
        notes.insert(0, texts.reason(failure, preserved));
        color = visuals.error_fg_color;
    }
    (!notes.is_empty()).then(|| (notes.join(" · "), color))
}
