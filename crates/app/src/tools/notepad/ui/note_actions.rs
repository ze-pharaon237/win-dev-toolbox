//! Ce que je demande dans la liste, les onglets et la corbeille, et son effet (RG-350 à RG-352, RG-416).

use std::path::PathBuf;

use chrono::Local;
use eframe::egui::Context;

use super::{
    confirmation::Confirmation,
    loading::DiskEnd,
    renaming::{NamePlace, Renaming},
};
use crate::core::logger::Event;
use crate::tools::notepad::{
    NAME, NotepadTool, OpenNote,
    domain::{
        keeping::Failure, note_files::ReadProblem, note_format::Note, note_index::NoteId,
        note_list::NoteList,
    },
    texts::Texts,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NoteAction {
    New,
    /// RG-443
    Open,
    /// RG-453
    Drop(Vec<PathBuf>),
    Show(NoteId),
    /// RG-427 : trouvée par « Chercher partout ».
    ShowFound(NoteId),
    Export(NoteId),
    CloseTab(NoteId),
    /// Jusqu'à ce rang.
    MoveTab(NoteId, usize),
    StartRenaming(NoteId, NamePlace),
    CancelRenaming,
    Rename(NoteId, String),
    Duplicate(NoteId),
    Pin(NoteId, bool),
    /// RG-361 : avec une confirmation si elle est épinglée.
    AskToRemove(NoteId),
    TogglePanel,
    ShowTrash,
    HideTrash,
    Restore(NoteId),
    Ask(Confirmation),
}

impl NotepadTool {
    pub(in crate::tools::notepad) fn act_on_notes(
        &mut self,
        ctx: &Context,
        action: NoteAction,
        texts: &Texts,
    ) {
        self.has_failed_action = false;
        self.has_failed_export = false;
        self.import_problem = None;
        self.drop_refusal = None;
        self.is_index_touched = true;
        match action {
            NoteAction::New => {
                let Some(list) = &self.list else { return };
                let number = list.next_number(|name| texts.note_number(name));
                self.create_note(ctx, texts.note_name(number));
            }
            NoteAction::Open => self.ask_to_open(ctx, texts),
            NoteAction::Drop(files) => self.receive_drop(ctx, files),
            NoteAction::Show(id) => self.show_note(ctx, id),
            NoteAction::ShowFound(id) => {
                self.show_note(ctx, id);
                self.wanted_search = Some((id, self.everywhere.text.clone()));
            }
            NoteAction::Export(id) => self.ask_to_export(id),
            NoteAction::CloseTab(id) => self.close_tab(ctx, id),
            NoteAction::MoveTab(id, to) => {
                if let Some(list) = &mut self.list {
                    list.move_tab(id, to);
                }
                self.focus_note();
            }
            NoteAction::StartRenaming(id, place) => {
                let name = self.list.as_ref().map(|list| list.name(id).to_owned());
                self.renaming = name.map(|name| Renaming::new(id, place, name));
            }
            NoteAction::CancelRenaming => {
                self.renaming = None;
                self.focus_note();
            }
            NoteAction::Rename(id, name) => {
                self.renaming = None;
                self.rename_note(ctx, id, &name);
                self.focus_note();
            }
            NoteAction::Duplicate(id) => self.duplicate_note(ctx, id, texts),
            NoteAction::Pin(id, is_pinned) => {
                if let Some(list) = &mut self.list {
                    list.set_pinned(id, is_pinned);
                }
                self.focus_note();
            }
            NoteAction::AskToRemove(id) => {
                let is_pinned = self.list.as_ref().is_some_and(|list| list.is_pinned(id));
                if self.format_of(id).is_some() {
                    // RG-447
                    self.leave(ctx, id);
                } else if self.files.is_none() {
                    self.confirmation = Some(Confirmation::RemoveForGood(id));
                } else if is_pinned {
                    self.confirmation = Some(Confirmation::RemovePinned(id));
                } else {
                    self.remove_note(ctx, id, texts);
                }
            }
            NoteAction::TogglePanel => {
                self.is_panel_hidden = !self.is_panel_hidden;
                self.focus_note();
            }
            NoteAction::ShowTrash => {
                self.is_trash_shown = true;
                self.erase_old_notes(ctx);
            }
            NoteAction::HideTrash => {
                self.is_trash_shown = false;
                self.focus_note();
            }
            NoteAction::Restore(id) => self.restore_note(ctx, id),
            NoteAction::Ask(confirmation) => self.confirmation = Some(confirmation),
        }
        // Tout de suite à l'écran, sans attendre la souris.
        ctx.request_repaint();
    }

    fn focus_note(&mut self) {
        if let Some(note) = &mut self.note {
            note.editor.take_focus();
        }
    }

    /// RG-352, RG-416
    pub(super) fn create_note(&mut self, ctx: &Context, name: String) {
        let Some(list) = &mut self.list else { return };
        let id = list.create(name, Local::now().timestamp());
        self.others.insert(id, OpenNote::new(id, Vec::new()));
        self.show_note(ctx, id);
    }

    /// RG-351, RG-419
    pub(super) fn close_tab(&mut self, ctx: &Context, id: NoteId) {
        if !self.ask_before_closing_tab(ctx, id, false) {
            self.close_tab_now(ctx, id);
        }
    }

    /// Sans question : elle a eu sa réponse.
    pub(super) fn close_tab_now(&mut self, ctx: &Context, id: NoteId) {
        let Some(note) = self.loaded_note(id) else {
            if let Some(list) = &mut self.list {
                list.close_tab(id);
            }
            return self.show_current_tab(ctx);
        };
        // RG-358 : il faut d'abord choisir une des deux versions.
        if note.keeping.failure() == Some(Failure::ChangedOutside) {
            return self.show_note(ctx, id);
        }
        // Un dernier essai, si le précédent a échoué.
        if note.keeping.failure().is_some() && !note.keeping.is_manual() {
            note.keeping.changed(0.0);
        }
        if let Some(list) = &mut self.list {
            list.close_tab(id);
        }
        self.show_current_tab(ctx);
        self.save_now(ctx);
    }

    fn rename_note(&mut self, ctx: &Context, id: NoteId, name: &str) {
        let Some(list) = &mut self.list else { return };
        if list.name(id) == name {
            return;
        }
        let Some(old_name) = list.rename(id, name) else {
            return;
        };
        let name = list.name(id).to_owned();
        let now = ctx.input(|input| input.time);
        let has_folder = self.files.is_some();
        let mut is_open = false;
        if let Some(note) = self.loaded_note(id) {
            // RG-450 : le nom n'attend pas le texte, sauf si la note n'a pas encore de fichier.
            is_open = note.keeping.is_manual() && note.keeping.has_file() && has_folder;
            if !is_open {
                note.changed(now, has_folder);
                return;
            }
        }
        self.queue(ctx, move |files| DiskEnd::Renamed {
            id,
            names: [old_name, name.clone()],
            result: files.rename(id, name, is_open),
        });
    }

    pub(super) fn was_renamed(
        &mut self,
        id: NoteId,
        [old_name, name]: &[String; 2],
        result: Result<Option<i64>, Failure>,
    ) -> bool {
        self.is_index_touched = true;
        let Some(list) = &mut self.list else {
            return false;
        };
        if let Ok(modified) = result {
            // La note a pu être lue juste avant, avec son ancien nom.
            list.rename(id, name);
            if let Some(modified) = modified {
                list.saved(id, modified);
                if let Some(note) = self.loaded_note(id) {
                    note.keeping.saved_on(modified);
                }
            }
            return false;
        }
        list.rename(id, old_name);
        self.write_failure();
        self.has_failed_action = true;
        true
    }

    /// RG-352 : la copie s'ouvre dans un nouvel onglet, et s'enregistre comme une nouvelle note.
    fn duplicate_note(&mut self, ctx: &Context, id: NoteId, texts: &Texts) {
        let lines = self
            .loaded_note(id)
            .map(|note| note.as_note(note.editing.text().lines().clone()));
        let Some(list) = &mut self.list else { return };
        let name = texts.note_copy(list.name(id));
        let copy = list.create(name, Local::now().timestamp());
        if let Some(lines) = lines {
            self.add_copy(ctx, copy, OpenNote::new(copy, lines));
            return self.show_note(ctx, copy);
        }
        // Avant de l'afficher : elle n'a pas de fichier à lire.
        self.reading.insert(copy);
        self.queue(ctx, move |files| DiskEnd::Copied {
            id: copy,
            result: Box::new(files.read_copy(id)),
            is_import: false,
        });
        self.show_note(ctx, copy);
    }

    fn add_copy(&mut self, ctx: &Context, id: NoteId, mut note: OpenNote) {
        self.reading.remove(&id);
        let now = ctx.input(|input| input.time);
        note.changed(now, self.files.is_some());
        self.arrive(note);
    }

    pub(super) fn was_copied(
        &mut self,
        ctx: &Context,
        id: NoteId,
        result: Result<Note, ReadProblem>,
        is_import: bool,
    ) -> bool {
        let is_listed = self
            .list
            .as_ref()
            .is_some_and(|list| list.get(id).is_some());
        match result {
            // Supprimée avant même d'être lue.
            Ok(_) if !is_listed => {}
            Ok(note) => self.add_copy(ctx, id, OpenNote::new(id, note.lines)),
            Err(problem) => {
                self.reading.remove(&id);
                self.list.as_mut().and_then(|list| list.take(id));
                if is_import {
                    self.import_problem = Some(problem);
                    self.logger.write(Event::ContentUnreadable { tool: NAME });
                } else {
                    self.has_failed_action = true;
                    self.write_failure();
                }
                self.show_current_tab(ctx);
                return true;
            }
        }
        false
    }

    /// RG-416 : aucune note du tout.
    pub(super) fn has_no_note(&self) -> bool {
        self.list.as_ref().is_some_and(NoteList::is_empty)
    }
}
