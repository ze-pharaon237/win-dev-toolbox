//! Les onglets des notes ouvertes, puis les tâches restantes et « Enregistrer » (RG-351, RG-373, RG-419,
//! RG-451).

use eframe::egui::{
    Align, Align2, Button, CursorIcon, FontId, Layout, Rect, Response, RichText, ScrollArea, Sense,
    Stroke, StrokeKind, TextStyle, TextWrapMode, Ui, Vec2, WidgetInfo, WidgetText, accesskit::Role,
    pos2, vec2,
};
use egui_phosphor::regular as icons;

use super::{note_actions::NoteAction, note_menu::NoteMenu, renaming::NamePlace};
use crate::{
    tools::notepad::{
        NotepadTool, View,
        domain::{notes::note_list::Entry, shortcuts::Shortcut},
        texts::Texts,
        ui::{
            actions::{Action, ViewAction},
            encryption::locked_note,
            formatting_bar::LEAST_BUTTON,
        },
    },
    ui::components::buttons::icon_button,
};

const HEIGHT: f32 = 32.0;
const LONGEST_NAME: f32 = 150.0;
const PADDING: Vec2 = vec2(10.0, 7.0);
/// La zone de la croix (RG-392), et son dessin.
const CROSS: f32 = 24.0;
const CROSS_SIZE: f32 = 12.0;
const RADIUS: u8 = 6;
/// Le trait sous l'onglet affiché.
const UNDERLINE: f32 = 3.0;
const GAP: f32 = 2.0;

impl NotepadTool {
    pub(in crate::tools::notepad::ui) fn show_tabs(
        &mut self,
        ui: &mut Ui,
        texts: &Texts,
        actions: &mut Vec<Action>,
    ) {
        ui.allocate_ui_with_layout(
            vec2(ui.available_width(), HEIGHT),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.spacing_mut().item_spacing.x = GAP;
                if self.panel.is_hidden {
                    let icon = icons::CARET_DOUBLE_RIGHT;
                    if icon_button::discreet(ui, icon, &texts.show_notes) {
                        actions.push(Action::Notes(NoteAction::TogglePanel));
                    }
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    self.show_tasks_left(ui, texts, actions);
                    self.show_save_button(ui, texts, actions);
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        self.show_row_of_tabs(ui, texts, actions);
                    });
                });
            },
        );
    }

    /// RG-373
    fn show_tasks_left(&mut self, ui: &mut Ui, texts: &Texts, actions: &mut Vec<Action>) {
        let Some(note) = self.note.as_mut().filter(|_| !self.panel.is_trash_shown) else {
            return;
        };
        let count = texts.to_do(note.tasks_left.get(&note.editing));
        let is_open = matches!(note.view, View::Tasks(_));
        let text = format!("{} {count}", icons::CHECK_SQUARE);
        let button = Button::selectable(is_open, text).frame_when_inactive(true);
        // RG-463 : dans le source, les tâches ne sont que du texte.
        let is_enabled = !note.view.is_source();
        let response = ui.add_enabled(is_enabled, button.min_size(LEAST_BUTTON));
        response.widget_info(|| WidgetInfo::selected(Role::Button, is_enabled, is_open, &count));
        let shortcut = (self.settings.shortcut_key, Shortcut::TasksLeft);
        let name = &texts.tasks_left;
        if self.keys.finish(ui, response, texts, name, shortcut) {
            actions.push(if is_open {
                Action::View(ViewAction::ShowNote)
            } else {
                Action::View(ViewAction::ShowTasks)
            });
        }
    }

    fn show_row_of_tabs(&mut self, ui: &mut Ui, texts: &Texts, actions: &mut Vec<Action>) {
        let room = (ui.available_width() - LEAST_BUTTON.x - GAP).max(0.0);
        // Sans ascenseur : il cacherait les noms. La molette et l'onglet affiché suffisent.
        ui.style_mut().always_scroll_the_only_direction = true;
        ScrollArea::horizontal()
            .id_salt("note_tabs")
            .max_width(room)
            .scroll_bar_visibility(eframe::egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
            .show(ui, |ui| {
                ui.horizontal(|ui| self.show_each_tab(ui, texts, actions));
            });
        if icon_button::discreet(ui, icons::PLUS, &texts.new_note_help) {
            actions.push(Action::Notes(NoteAction::New));
        }
    }

    fn show_each_tab(&mut self, ui: &mut Ui, texts: &Texts, actions: &mut Vec<Action>) {
        let Some(list) = &self.list else { return };
        let shown = list.shown();
        // Pas à chaque image : la molette doit pouvoir s'en éloigner.
        let is_new = self.panel.revealed_tab != shown;
        self.panel.revealed_tab = shown;
        let mut places: Vec<Rect> = Vec::new();
        let mut dragged = None;
        for (rank, tab) in list.tabs().iter().enumerate() {
            let Some(entry) = list.get(tab.id) else {
                continue;
            };
            if let Some(renaming) = &mut self.panel.renaming
                && renaming.is_at(entry.id, NamePlace::Tab)
            {
                let start = ui.cursor().min;
                renaming.show(ui, texts, LONGEST_NAME, PADDING, actions);
                places.push(Rect::from_min_size(start, vec2(LONGEST_NAME, HEIGHT)));
                continue;
            }
            let is_current = !self.panel.is_trash_shown && shown == Some(entry.id);
            let is_locked = self.is_locked(entry.id);
            let (response, is_closed) = ui
                .push_id(entry.id, |ui| {
                    show_tab(ui, texts, entry, is_current, is_locked)
                })
                .inner;
            if is_new && shown == Some(entry.id) {
                response.scroll_to_me(None);
            }
            if is_closed {
                actions.push(Action::Notes(NoteAction::CloseTab(entry.id)));
            } else if response.double_clicked() && entry.can_be_renamed() {
                let action = NoteAction::StartRenaming(entry.id, NamePlace::Tab);
                actions.push(Action::Notes(action));
            } else if response.clicked() && !is_current {
                actions.push(Action::Notes(NoteAction::Show(entry.id)));
            }
            if response.dragged() {
                dragged = Some((rank, entry.id, response.interact_pointer_pos()));
            }
            let menu = NoteMenu {
                texts,
                entry,
                is_pinned: list.is_pinned(entry.id),
                has_folder: self.files.is_some(),
                is_locked,
                has_pin: self.encryption.has_pin,
            };
            menu.show(&response, NamePlace::Tab, actions);
            places.push(response.rect);
        }
        if let Some((from, id, Some(pointer))) = dragged {
            ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
            let to = rank_at(&places, from, pointer.x);
            if to != from {
                actions.push(Action::Notes(NoteAction::MoveTab(id, to)));
            }
        }
    }
}

/// RG-351 : un onglet tiré prend la place d'un voisin dès que la souris en passe le milieu.
fn rank_at(places: &[Rect], from: usize, x: f32) -> usize {
    let before = places[..from].iter().filter(|each| x < each.center().x);
    let after = places[from + 1..].iter().filter(|each| x > each.center().x);
    from + after.count() - before.count()
}

/// Rend vrai si sa croix est cliquée.
fn show_tab(
    ui: &mut Ui,
    texts: &Texts,
    entry: &Entry,
    is_current: bool,
    is_locked: bool,
) -> (Response, bool) {
    // RG-522
    let name = match locked_note::icon(entry.protection, is_locked) {
        Some(icon) => format!("{icon} {}", entry.name),
        None => entry.name.clone(),
    };
    let name = WidgetText::from(RichText::new(name));
    let name = name.into_galley(
        ui,
        Some(TextWrapMode::Truncate),
        LONGEST_NAME,
        TextStyle::Body,
    );
    let width = PADDING.x + name.size().x + CROSS;
    let (rect, response) = ui.allocate_exact_size(vec2(width, HEIGHT), Sense::click_and_drag());
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, is_current, &entry.name));
    let zone = Rect::from_min_max(pos2(rect.right() - CROSS, rect.top()), rect.max);
    let cross = ui.interact(zone, response.id.with("close"), Sense::click());
    let help = texts.close_tab(&entry.name);
    cross.widget_info(|| WidgetInfo::labeled(Role::Button, true, &help));

    let (painter, visuals) = (ui.painter(), ui.visuals());
    let accent = visuals.selection.bg_fill;
    if is_current || response.hovered() || cross.hovered() {
        painter.rect_filled(rect, RADIUS, visuals.faint_bg_color);
    }
    if is_current {
        // RG-02 : un trait, pas seulement une couleur.
        let top = pos2(rect.left(), rect.bottom() - UNDERLINE);
        painter.rect_filled(Rect::from_min_max(top, rect.max), 0.0, accent);
    }
    for (focused, place) in [(&response, rect), (&cross, zone)] {
        if focused.has_focus() {
            let edge = Stroke::new(1.5, accent);
            painter.rect_stroke(place, RADIUS, edge, StrokeKind::Inside);
        }
    }
    let at = pos2(
        rect.left() + PADDING.x,
        rect.center().y - name.size().y / 2.0,
    );
    let color = if cross.hovered() {
        visuals.strong_text_color()
    } else {
        visuals.weak_text_color()
    };
    let font = FontId::proportional(CROSS_SIZE);
    painter.text(zone.center(), Align2::CENTER_CENTER, icons::X, font, color);
    painter.galley(at, name, visuals.text_color());
    let is_closed = cross.on_hover_text(help).clicked();
    (response, is_closed)
}
