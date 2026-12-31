//! Le panneau de gauche : « Nouvelle », « Rechercher partout », les notes, puis la corbeille (RG-350, RG-352,
//! RG-365, RG-414).

use std::time::Duration;

use chrono::Local;
use eframe::egui::{
    Align, Button, Frame, Layout, Margin, Rect, ScrollArea, Ui, UiBuilder, WidgetInfo,
    accesskit::Role, vec2,
};
use egui_phosphor::regular as icons;

use super::{
    note_actions::NoteAction,
    note_menu::NoteMenu,
    renaming::{NamePlace, Renaming},
};
use crate::{
    core::i18n::GapTexts,
    tools::notepad::{
        NotepadTool,
        domain::{notes::note_index::NoteId, search::MOST, shortcuts::Shortcut},
        texts::Texts,
        ui::{
            actions::Action, encryption::locked_note, formatting_bar::LEAST_BUTTON,
            search::search_everywhere::Match,
        },
    },
    ui::{
        components::{
            buttons::icon_button,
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

/// Le panneau et les onglets, tels qu'ils sont à l'écran.
pub struct PanelState {
    pub splitter: Splitter,
    /// RG-350
    pub is_hidden: bool,
    pub is_trash_shown: bool,
    /// Le dernier onglet que la rangée a fait défiler jusqu'à lui.
    pub revealed_tab: Option<NoteId>,
    pub renaming: Option<Renaming>,
}

impl Default for PanelState {
    fn default() -> Self {
        Self {
            splitter: splitter(None),
            is_hidden: false,
            is_trash_shown: false,
            revealed_tab: None,
            renaming: None,
        }
    }
}

impl NotepadTool {
    pub(in crate::tools::notepad::ui) fn show_notes_panel(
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
                    self.searches.everywhere.show(ui, texts);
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
                // RG-443
                ui.add_enabled_ui(self.files.is_some(), |ui| {
                    if icon_button::discreet(ui, icons::FOLDER_OPEN, &texts.open_help) {
                        actions.push(Action::Notes(NoteAction::Open));
                    }
                });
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
        let notes: Vec<_> = list.iter().map(|entry| (entry.id, &*entry.name)).collect();
        let found = self.searches.everywhere.filter(&notes);
        let is_empty = found.is_empty() && !notes.is_empty();
        for (id, matched) in found {
            let Some(entry) = list.get(id) else { continue };
            if let Some(renaming) = &mut self.panel.renaming
                && renaming.is_at(id, NamePlace::List)
            {
                renaming.show(ui, texts, f32::INFINITY, list_row::PADDING, actions);
                continue;
            }
            let details = if let Match::Content(count) = matched {
                texts.results(count, count >= MOST)
            } else if entry.is_readable {
                let is_recent = now - entry.modified < RECENT;
                let at = if is_recent { now } else { entry.modified };
                let change = if is_recent {
                    u64::try_from(RECENT - (now - entry.modified)).ok()
                } else {
                    GapTexts::age_changes_in(at, now)
                };
                changes_in = changes_in.into_iter().chain(change).min();
                let mut age = texts.modified_at(at, now);
                age = texts.protected_note(entry.protection, age);
                match &entry.outside {
                    Some(_) => texts.outside_file(&age),
                    None => age,
                }
            } else {
                texts.unreadable.clone()
            };
            let is_current = !self.panel.is_trash_shown && list.shown() == Some(id);
            let is_pinned = list.is_pinned(id);
            let row = ListRow {
                name: &entry.name,
                details: &details,
                is_current,
                is_pinned,
                // RG-522
                icon: locked_note::icon(entry.protection, self.is_locked(id)),
            };
            let mut response = ui.push_id(id, |ui| row.show(ui)).inner;
            if let Some(file) = &entry.outside {
                response = response.on_hover_text(&file.path);
            }
            // RG-169, RG-352 : le premier clic a déjà ouvert la note.
            if response.double_clicked() && entry.can_be_renamed() {
                let action = NoteAction::StartRenaming(id, NamePlace::List);
                actions.push(Action::Notes(action));
            } else if response.clicked() && matched != Match::Name {
                actions.push(Action::Notes(NoteAction::ShowFound(id)));
            } else if response.clicked() && !is_current {
                actions.push(Action::Notes(NoteAction::Show(id)));
            }
            let menu = NoteMenu {
                texts,
                entry,
                is_pinned,
                has_folder: self.files.is_some(),
                is_locked: self.is_locked(id),
                has_pin: self.encryption.has_pin,
            };
            menu.show(&response, NamePlace::List, actions);
        }
        if self.searches.everywhere.is_waiting() {
            ui.weak(&texts.searching);
        } else if is_empty {
            ui.weak(&texts.nothing_found);
        }
        // RG-350 : l'âge affiché reste juste, même sans rien toucher.
        if let Some(seconds) = changes_in {
            ui.ctx().request_repaint_after(Duration::from_secs(seconds));
        }
    }

    /// RG-418 : sans dossier modifiable, il n'y a pas de corbeille.
    fn show_trash_button(&self, ui: &mut Ui, texts: &Texts, actions: &mut Vec<Action>) {
        let text = format!("{} {}", icons::TRASH, texts.trash);
        let button = Button::selectable(self.panel.is_trash_shown, text)
            .min_size(vec2(ui.available_width(), LEAST_BUTTON.y));
        let is_enabled = self.files.is_some();
        let response = ui.add_enabled(is_enabled, button);
        let is_shown = self.panel.is_trash_shown;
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
