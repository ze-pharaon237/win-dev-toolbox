//! La barre du haut, sur toute la largeur de l'outil : à gauche les notes et « Aujourd'hui », au centre la
//! mise en forme, à droite le reste et les tâches restantes (RG-569 à RG-573).

use eframe::egui::{
    Align, Button, Layout, Popup, Rect, Sense, Ui, UiBuilder, Vec2, WidgetInfo, accesskit::Role,
    pos2, vec2,
};
use egui_phosphor::regular as icons;

use super::{
    actions::{Action, DayAction, ViewAction},
    color_icons,
    formatting_bar::{
        self, Bar, LEAST_BUTTON,
        day_picker::{self, Picked},
    },
    link_bubble::LinkEnd,
    notes::note_actions::NoteAction,
};
use crate::tools::notepad::{
    NotepadTool, View,
    domain::{
        shortcuts::Shortcut,
        text::{line_kind::LineKind, style::Style},
    },
    texts::Texts,
};
use crate::ui::components::buttons::panel_button;

const HEIGHT: f32 = 32.0;
/// Au moins, avant la partie de droite.
const GAP: f32 = 12.0;
/// RG-572 : quand les boutons sont serrés.
const TIGHT_GAP: f32 = 4.0;
/// Entre les boutons et le trait.
const LINE_GAP: f32 = 5.0;

/// RG-572 : ce que la barre a retiré pour tenir sur une ligne, du plus large au plus étroit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Fit {
    #[default]
    Whole,
    /// Les tâches restantes n'ont plus que leur nombre.
    ShortTasks,
    /// « Aujourd'hui » n'a plus que son icône.
    ShortToday,
    /// Les boutons sont plus serrés.
    Tight,
    /// Une seule suite de boutons, qui passe à la ligne.
    Wrapped,
}

const FITS: [Fit; 5] = [
    Fit::Whole,
    Fit::ShortTasks,
    Fit::ShortToday,
    Fit::Tight,
    Fit::Wrapped,
];

#[derive(Clone, Copy)]
enum Part {
    Left,
    Center,
    Right,
}

const PARTS: [Part; 3] = [Part::Left, Part::Center, Part::Right];

/// Les largeurs de l'image d'avant : une partie se place selon celle des autres.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TopBar {
    fit: usize,
    parts: [f32; 3],
    /// Celle de toute la barre, pour chaque `Fit`.
    whole: [f32; 5],
}

impl TopBar {
    /// Un bouton vient peut-être d'apparaître ou de partir : la barre plus large a changé d'autant.
    fn measured(&mut self, width: f32) {
        let (wider, rest) = self.whole.split_at_mut(self.fit);
        if rest[0] > 0.0 {
            for each in wider {
                *each += width - rest[0];
            }
        }
        rest[0] = width;
    }
}

static NO_KIND: LineKind = LineKind::Text;

impl NotepadTool {
    pub(super) fn show_top_bar(
        &mut self,
        ui: &mut Ui,
        texts: &Texts,
        asked: Option<Shortcut>,
        actions: &mut Vec<Action>,
    ) {
        // RG-389 : même refermé dans cette image, par `Échap` par exemple.
        let was_open = Popup::is_any_open(ui.ctx()) || self.picked_day.is_some();
        let before = self.panel.top_bar;
        let mut bar = before;
        let room = ui.available_width();
        ui.spacing_mut().item_spacing.y = 0.0;
        let fit = FITS[bar.fit];
        if fit == Fit::Wrapped {
            ui.horizontal_wrapped(|ui| {
                for part in PARTS {
                    self.show_part(ui, part, fit, texts, asked, actions);
                }
            });
        } else {
            let (row, _) = ui.allocate_exact_size(vec2(room, HEIGHT), Sense::hover());
            let [left, _, right] = bar.parts;
            // RG-569 : la mise en forme suit « Aujourd'hui ». Le reste est tout à droite.
            let starts = [row.left(), row.left() + left, row.right() - right];
            for (at, part) in PARTS.into_iter().enumerate() {
                let place = Rect::from_min_max(pos2(starts[at], row.top()), row.max);
                let mut ui = ui.new_child(
                    UiBuilder::new()
                        .max_rect(place)
                        .id_salt(("top_bar", at))
                        .layout(Layout::left_to_right(Align::Center)),
                );
                self.show_part(&mut ui, part, fit, texts, asked, actions);
                bar.parts[at] = ui.min_rect().width().ceil();
            }
            let gap = if fit == Fit::Tight { TIGHT_GAP } else { GAP };
            bar.measured(bar.parts.iter().sum::<f32>() + gap);
        }
        if fit != Fit::Wrapped && bar.whole[bar.fit] > room {
            bar.fit += 1;
        } else if bar.fit > 0 && bar.whole[bar.fit - 1] <= room {
            bar.fit -= 1;
        }
        self.panel.top_bar = bar;
        // RG-592 : un trait sépare la barre du reste.
        let (below, _) = ui.allocate_exact_size(vec2(room, LINE_GAP), Sense::hover());
        let line = ui.visuals().window_stroke;
        ui.painter().hline(below.x_range(), below.bottom(), line);
        if bar != before {
            // Recommence l'image, pour ne jamais montrer deux parties l'une sur l'autre.
            ui.ctx().request_discard("notepad top bar");
            ui.ctx().request_repaint();
        }
        // RG-389 : le clavier reste à la note, sinon les flèches iraient d'un bouton à l'autre.
        if (was_open || Popup::is_any_open(ui.ctx()))
            && let Some(note) = &mut self.note
        {
            note.take_focus();
        }
    }

    fn show_part(
        &mut self,
        ui: &mut Ui,
        part: Part,
        fit: Fit,
        texts: &Texts,
        asked: Option<Shortcut>,
        actions: &mut Vec<Action>,
    ) {
        let is_tight = fit >= Fit::Tight;
        formatting_bar::use_flat_buttons(ui);
        ui.spacing_mut().item_spacing = Vec2::splat(formatting_bar::spacing(is_tight));
        ui.spacing_mut().button_padding = formatting_bar::padding(is_tight);
        match part {
            Part::Left => {
                self.show_list_buttons(ui, texts, actions);
                formatting_bar::separator(ui, is_tight);
                let is_short = fit >= Fit::ShortToday;
                let note = self.note.as_mut();
                let days = note.map_or(0, |note| note.counts.of(&note.editing).days);
                let bar = self.bar(texts, asked, is_tight);
                let day_menu = formatting_bar::show_days(ui, bar, is_short, days, actions);
                let today = (self.today)();
                if let Some(day) = &mut self.picked_day {
                    match day_picker::show(ui, &day_menu, texts, day, today) {
                        Some(Picked::Day(day)) => actions.push(Action::Day(DayAction::Open(day))),
                        Some(Picked::Closed) => self.picked_day = None,
                        None => {}
                    }
                }
                formatting_bar::separator(ui, is_tight);
            }
            Part::Center => {
                let bar = self.bar(texts, asked, is_tight);
                let link = formatting_bar::show_formatting(ui, bar, actions);
                let bubble = self.link_bubble.as_mut();
                let end = bubble.and_then(|bubble| bubble.show(ui, &link, texts));
                self.end_link(end);
            }
            Part::Right => {
                let is_short = fit >= Fit::ShortTasks;
                self.show_save_button(ui, texts, is_short, actions);
                let bar = self.bar(texts, asked, is_tight);
                formatting_bar::show_other_buttons(ui, bar, actions);
                self.show_tasks_left(ui, texts, is_short, actions);
            }
        }
    }

    fn end_link(&mut self, end: Option<LinkEnd>) {
        let Some(end) = end else { return };
        let is_cancelled = match end {
            LinkEnd::Put { text, address } => {
                if let Some(note) = &mut self.note {
                    note.editing.put_link(&text, &address);
                    note.editor.show_cursor();
                }
                false
            }
            LinkEnd::Removed => {
                if let Some(note) = &mut self.note {
                    note.editing.remove_link();
                    note.take_focus();
                }
                false
            }
            LinkEnd::Closed(is_cancelled) => is_cancelled,
        };
        self.close_link(is_cancelled);
    }

    /// RG-573 : sans note à l'écran, la barre reste, grisée.
    fn bar<'a>(&'a self, texts: &'a Texts, asked: Option<Shortcut>, is_tight: bool) -> Bar<'a> {
        let note = self.note.as_ref().filter(|_| self.is_note_shown());
        Bar {
            texts,
            settings: &self.settings,
            keys: &self.keys,
            here: note.map_or(Style::default(), |note| note.editing.style_here()),
            kind: note.map_or(&NO_KIND, |note| note.editing.kind_here()),
            language: note.and_then(|note| {
                let editing = &note.editing;
                editing.language(editing.selection().start().line)
            }),
            outside: note.and_then(|note| note.outside),
            is_source: note.is_some_and(|note| note.view.is_source()),
            asked,
            is_active: note.is_some(),
            // RG-416
            can_start: self.has_no_note() && !self.panel.is_trash_shown,
            is_tight,
        }
    }

    /// RG-570
    fn show_list_buttons(&self, ui: &mut Ui, texts: &Texts, actions: &mut Vec<Action>) {
        let is_open = !self.panel.is_hidden;
        let name = if is_open {
            &texts.hide_notes
        } else {
            &texts.show_notes
        };
        // RG-729
        if panel_button::show(ui, is_open, name) {
            actions.push(Action::Notes(NoteAction::TogglePanel));
        }
        let new = ui.add(Button::new(color_icons::NEW_NOTE).min_size(LEAST_BUTTON));
        let name = &texts.new_note_help;
        new.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
        let shortcut = (self.settings.shortcut_key, Shortcut::NewNote);
        if self.keys.finish(ui, new, texts, name, shortcut) {
            actions.push(Action::Notes(NoteAction::New));
        }
        // RG-443
        let has_files = self.files.is_some();
        let open = Button::new(color_icons::OPEN_FILE).min_size(LEAST_BUTTON);
        let open = ui.add_enabled(has_files, open);
        open.widget_info(|| WidgetInfo::labeled(Role::Button, has_files, &texts.open_help));
        if open.on_hover_text(&texts.open_help).clicked() {
            actions.push(Action::Notes(NoteAction::Open));
        }
    }

    /// RG-373
    fn show_tasks_left(
        &mut self,
        ui: &mut Ui,
        texts: &Texts,
        is_short: bool,
        actions: &mut Vec<Action>,
    ) {
        let Some(note) = self.note.as_mut().filter(|_| !self.panel.is_trash_shown) else {
            return;
        };
        let count = note.counts.of(&note.editing).tasks_left;
        let label = texts.to_do(count);
        let is_open = matches!(note.view, View::Tasks(_));
        let text = if is_short {
            format!("{} {count}", icons::CHECK_SQUARE)
        } else {
            format!("{} {label}", icons::CHECK_SQUARE)
        };
        let button = Button::selectable(is_open, text).frame_when_inactive(true);
        // RG-463 : dans le source, les tâches ne sont que du texte.
        let is_enabled = !note.view.is_source();
        let response = ui.add_enabled(is_enabled, button.min_size(LEAST_BUTTON));
        response.widget_info(|| WidgetInfo::selected(Role::Button, is_enabled, is_open, &label));
        let shortcut = (self.settings.shortcut_key, Shortcut::TasksLeft);
        if self
            .keys
            .finish(ui, response, texts, &texts.tasks_left, shortcut)
        {
            actions.push(Action::View(if is_open {
                ViewAction::ShowNote
            } else {
                ViewAction::ShowTasks
            }));
        }
    }
}
