//! Le panneau de gauche : « Nouvelle », toutes les notes, puis la corbeille (RG-350, RG-352, RG-414).

use std::time::Duration;

use chrono::Local;
use eframe::egui::{
    Align, Button, Frame, Layout, Margin, Rect, ScrollArea, Ui, UiBuilder, WidgetInfo,
    accesskit::Role, vec2,
};
use egui_phosphor::regular as icons;

use super::{
    actions::Action, formatting_bar::LEAST_BUTTON, note_actions::NoteAction, note_menu::NoteMenu,
    renaming::NamePlace,
};
use crate::{
    core::i18n::GapTexts,
    tools::notepad::{NotepadTool, domain::shortcuts::Shortcut, texts::Texts},
    ui::{
        components::{
            icon_button,
            list_row::{self, ListRow},
            splitter::{Direction, Splitter},
        },
        style,
    },
};

const PADDING: Margin = Margin::same(8);
const ROW_GAP: f32 = 4.0;
/// Le plus étroit : le panneau, puis la note et sa barre.
const MINIMUMS: [f32; 2] = [150.0, 560.0];
const DEFAULT_SHARE: f32 = 0.2;
/// En dessous, l'âge d'une note reste « à l'instant » : la liste ne change pas chaque seconde.
const RECENT: i64 = 60;

/// `size` : retenue d'une ouverture à l'autre, en millièmes.
pub fn splitter(size: Option<u16>) -> Splitter {
    Splitter::new(Direction::Columns, DEFAULT_SHARE)
        .with_minimums(MINIMUMS)
        .with_size(size)
}

impl NotepadTool {
    pub(super) fn show_notes_panel(
        &mut self,
        ui: &mut Ui,
        area: Rect,
        texts: &Texts,
        actions: &mut Vec<Action>,
    ) {
        ui.scope_builder(UiBuilder::new().max_rect(area).id_salt("notes"), |ui| {
            Frame::new()
                .fill(ui.visuals().window_fill)
                .stroke(ui.visuals().window_stroke)
                .corner_radius(style::CARD_RADIUS)
                .inner_margin(PADDING)
                .show(ui, |ui| {
                    ui.set_min_size(ui.available_size());
                    self.show_panel_buttons(ui, texts, actions);
                    ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                        self.show_trash_button(ui, texts, actions);
                        ui.with_layout(Layout::top_down(Align::Min), |ui| {
                            ScrollArea::vertical()
                                .id_salt("notes_list")
                                .auto_shrink(false)
                                .min_scrolled_height(0.0)
                                .show(ui, |ui| self.show_rows_of_notes(ui, texts, actions));
                        });
                    });
                });
        });
    }

    fn show_panel_buttons(&self, ui: &mut Ui, texts: &Texts, actions: &mut Vec<Action>) {
        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if icon_button::discreet(ui, icons::CARET_DOUBLE_LEFT, &texts.hide_notes) {
                    actions.push(Action::Notes(NoteAction::TogglePanel));
                }
                let text = format!("{} {}", icons::PLUS, texts.new_note);
                let size = [ui.available_width(), ui.spacing().interact_size.y];
                let button = ui.add_sized(size, Button::new(text).truncate());
                // Un lecteur d'écran ne lit pas l'icône.
                button.widget_info(|| WidgetInfo::labeled(Role::Button, true, &texts.new_note));
                let shortcut = (self.settings.shortcut_key, Shortcut::NewNote);
                let name = &texts.new_note_help;
                if self.keys.finish(ui, button, texts, name, shortcut) {
                    actions.push(Action::Notes(NoteAction::New));
                }
            });
        });
    }

    fn show_rows_of_notes(&mut self, ui: &mut Ui, texts: &Texts, actions: &mut Vec<Action>) {
        let Some(list) = &self.list else { return };
        ui.spacing_mut().item_spacing.y = ROW_GAP;
        let now = Local::now().timestamp();
        let mut changes_in = None;
        for entry in list.iter() {
            let id = entry.id;
            if let Some(renaming) = &mut self.renaming
                && renaming.is_at(id, NamePlace::List)
            {
                renaming.show(ui, texts, f32::INFINITY, list_row::PADDING, actions);
                continue;
            }
            let details = if entry.is_readable {
                let is_recent = now - entry.modified < RECENT;
                let at = if is_recent { now } else { entry.modified };
                let change = if is_recent {
                    u64::try_from(RECENT - (now - entry.modified)).ok()
                } else {
                    GapTexts::age_changes_in(at, now)
                };
                changes_in = changes_in.into_iter().chain(change).min();
                texts.modified_at(at, now)
            } else {
                texts.unreadable.clone()
            };
            let is_current = !self.is_trash_shown && list.shown() == Some(id);
            let is_pinned = list.is_pinned(id);
            let row = ListRow {
                name: &entry.name,
                details: &details,
                is_current,
                is_pinned,
            };
            let response = ui.push_id(id, |ui| row.show(ui)).inner;
            // RG-169, RG-352 : le premier clic a déjà ouvert la note.
            if response.double_clicked() && entry.is_readable {
                let action = NoteAction::StartRenaming(id, NamePlace::List);
                actions.push(Action::Notes(action));
            } else if response.clicked() && !is_current {
                actions.push(Action::Notes(NoteAction::Show(id)));
            }
            let menu = NoteMenu {
                texts,
                entry,
                is_pinned,
                can_pin: self.files.is_some(),
            };
            menu.show(&response, NamePlace::List, actions);
        }
        // RG-350 : l'âge affiché reste juste, même sans rien toucher.
        if let Some(seconds) = changes_in {
            ui.ctx().request_repaint_after(Duration::from_secs(seconds));
        }
    }

    /// RG-418 : sans dossier modifiable, il n'y a pas de corbeille.
    fn show_trash_button(&self, ui: &mut Ui, texts: &Texts, actions: &mut Vec<Action>) {
        let text = format!("{} {}", icons::TRASH, texts.trash);
        let button = Button::selectable(self.is_trash_shown, text)
            .min_size(vec2(ui.available_width(), LEAST_BUTTON.y));
        let is_enabled = self.files.is_some();
        let response = ui.add_enabled(is_enabled, button);
        let is_shown = self.is_trash_shown;
        response
            .widget_info(|| WidgetInfo::selected(Role::Button, is_enabled, is_shown, &texts.trash));
        if response.clicked() {
            let action = if is_shown {
                NoteAction::HideTrash
            } else {
                NoteAction::ShowTrash
            };
            actions.push(Action::Notes(action));
        }
    }
}
