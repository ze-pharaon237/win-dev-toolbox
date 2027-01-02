//! Ce que je demande dans la liste et la corbeille, et son effet (RG-350 à RG-352, RG-416).

use std::path::PathBuf;

use chrono::Local;
use eframe::egui::Context;

use super::{confirmation::Confirmation, renaming::Renaming};
use crate::{
    core::logger::Event,
    tools::notepad::{
        NAME, NotepadTool, OpenNote,
        domain::{
            markdown::note_format::Note,
            notes::{
                keeping::Failure,
                note_files::{Access, FileState, ReadProblem},
                note_index::NoteId,
                note_list::{Group, NoteList},
                protection::Protection,
            },
        },
        texts::Texts,
        ui::{encryption::identity_check::AfterCheck, files::loading::DiskEnd},
    },
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NoteAction {
    New,
    /// RG-443
    Open,
    /// RG-453
    Drop(Vec<PathBuf>),
    Show(NoteId),
    /// RG-427 : trouvée par « Rechercher partout ».
    ShowFound(NoteId),
    Export(NoteId),
    CloseTab(NoteId),
    /// RG-578 : jusqu'à ce rang.
    Move(Group, NoteId, usize),
    StartRenaming(NoteId, Group),
    CancelRenaming,
    Rename(NoteId, String),
    Duplicate(NoteId),
    /// RG-526
    Unlock(NoteId),
    Lock(NoteId),
    Pin(NoteId, bool),
    /// RG-522 : avec la fenêtre des risques avant de chiffrer (RG-539).
    AskToProtect(NoteId, Protection),
    /// RG-758 : elle est déjà chiffrée, l'authentification s'ajoute.
    ChooseMethod(NoteId),
    /// RG-361 : avec une confirmation si elle est épinglée.
    AskToRemove(NoteId),
    TogglePanel,
    ShowTrash,
    HideTrash,
    Restore(NoteId),
    Ask(Confirmation),
}

impl NotepadTool {
    /// Les messages d'erreur au-dessus de la note, à l'action suivante.
    fn forget_problems(&mut self) {
        self.has_failed_action = false;
        self.encryption.is_refused = false;
        self.encryption.identity_problem = None;
        self.exports.has_failed = false;
        self.opens.problem = None;
        self.opens.drop_refusal = None;
    }

    pub(in crate::tools::notepad) fn act_on_notes(
        &mut self,
        ctx: &Context,
        action: NoteAction,
        texts: &Texts,
    ) {
        self.forget_problems();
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
                self.searches.wanted = Some((id, self.searches.everywhere.text.clone()));
            }
            NoteAction::Export(id) => self.with_identity(ctx, id, AfterCheck::Export, texts),
            NoteAction::CloseTab(id) => self.close_tab(ctx, id),
            NoteAction::Move(group, id, to) => {
                if let Some(list) = &mut self.list {
                    list.move_to(group, id, to);
                }
                self.focus_note();
            }
            NoteAction::StartRenaming(id, group) => {
                let name = self.list.as_ref().map(|list| list.name(id).to_owned());
                self.panel.renaming = name.map(|name| Renaming::new(id, group, name));
                // Le menu du clic droit vient de rendre le clavier à la note : elle le prendrait au champ.
                if let Some(note) = &mut self.note {
                    note.view.editor_mut(&mut note.editor).leave_focus();
                }
            }
            NoteAction::CancelRenaming => {
                self.panel.renaming = None;
                self.focus_note();
            }
            NoteAction::Rename(id, name) => {
                self.panel.renaming = None;
                self.rename_note(ctx, id, &name);
                self.focus_note();
            }
            NoteAction::Duplicate(id) => self.with_identity(ctx, id, AfterCheck::Duplicate, texts),
            NoteAction::Unlock(id) => self.with_identity(ctx, id, AfterCheck::Show, texts),
            NoteAction::Lock(id) => self.lock_note(ctx, id),
            NoteAction::Pin(id, is_pinned) => {
                if let Some(list) = &mut self.list {
                    list.set_pinned(id, is_pinned);
                }
                self.focus_note();
            }
            NoteAction::AskToProtect(id, protection) => {
                let before = self.list.as_ref().map(|list| list.protection(id));
                match (before, protection) {
                    (Some(Protection::None), _) => {
                        self.confirmation = Some(Confirmation::Encrypt(id));
                    }
                    // Moins protégée : les risques ont déjà été acceptés.
                    _ => self.with_identity(ctx, id, AfterCheck::Protect(protection), texts),
                }
            }
            NoteAction::ChooseMethod(id) => self.choose_method(ctx, id),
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
                self.panel.is_hidden = !self.panel.is_hidden;
                self.focus_note();
            }
            NoteAction::ShowTrash => {
                self.panel.is_trash_shown = true;
                self.erase_old_notes(ctx);
            }
            NoteAction::HideTrash => {
                self.panel.is_trash_shown = false;
                self.focus_note();
            }
            NoteAction::Restore(id) => self.restore_note(ctx, id),
            NoteAction::Ask(confirmation) => self.confirmation = Some(confirmation),
        }
        // Tout de suite à l'écran, sans attendre la souris.
        ctx.request_repaint();
    }

    pub(in crate::tools::notepad::ui) fn focus_note(&mut self) {
        if let Some(note) = &mut self.note {
            note.take_focus();
        }
    }

    /// RG-352, RG-416
    pub(in crate::tools::notepad::ui) fn create_note(&mut self, ctx: &Context, name: String) {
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
    pub(in crate::tools::notepad::ui) fn close_tab_now(&mut self, ctx: &Context, id: NoteId) {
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

    pub(in crate::tools::notepad::ui) fn was_renamed(
        &mut self,
        id: NoteId,
        [old_name, name]: &[String; 2],
        result: Result<Option<FileState>, Failure>,
    ) -> bool {
        self.is_index_touched = true;
        let Some(list) = &mut self.list else {
            return false;
        };
        if let Ok(file) = result {
            // La note a pu être lue juste avant, avec son ancien nom.
            list.rename(id, name);
            if let Some(file) = file {
                list.saved(id, file);
                if let Some(note) = self.loaded_note(id) {
                    note.keeping.saved_on(file.modified);
                }
            }
            return false;
        }
        list.rename(id, old_name);
        self.write_failure();
        self.has_failed_action = true;
        true
    }

    /// RG-352 : la copie s'ouvre, et s'enregistre comme une nouvelle note.
    pub(in crate::tools::notepad::ui) fn duplicate_note(
        &mut self,
        ctx: &Context,
        id: NoteId,
        texts: &Texts,
        access: Access,
    ) {
        let Some(list) = &mut self.list else { return };
        let name = texts.note_copy(list.name(id));
        let copy = list.create(name, Local::now().timestamp());
        // RG-524
        list.set_protection(copy, list.protection(id));
        if let Some(files) = self
            .files
            .as_ref()
            .filter(|_| list.protection(id).method().is_some())
        {
            // Son texte est affiché : le délai part de la même vérification que l'originale (RG-567).
            let now = ctx.input(|input| input.time);
            files.unlock(copy, files.unlocked_at(id).unwrap_or(now));
        }
        let copied = self.loaded().find(|note| note.id == id);
        if let Some(copied) = copied.map(|note| note.copy(copy)) {
            self.add_copy(ctx, copy, copied);
            return self.show_note(ctx, copy);
        }
        // Avant de l'afficher : elle n'a pas de fichier à lire.
        self.reading.insert(copy);
        self.queue(ctx, move |files| DiskEnd::Copied {
            id: copy,
            result: Box::new(files.read_copy(id, access)),
            imported: None,
        });
        self.show_note(ctx, copy);
    }

    fn add_copy(&mut self, ctx: &Context, id: NoteId, mut note: OpenNote) {
        self.reading.remove(&id);
        let now = ctx.input(|input| input.time);
        note.changed(now, self.files.is_some());
        self.arrive(note);
    }

    pub(in crate::tools::notepad::ui) fn was_copied(
        &mut self,
        ctx: &Context,
        id: NoteId,
        result: Result<Note, ReadProblem>,
        imported: Option<PathBuf>,
    ) -> bool {
        let is_listed = self
            .list
            .as_ref()
            .is_some_and(|list| list.get(id).is_some());
        match result {
            // Supprimée avant même d'être lue.
            Ok(_) if !is_listed => {}
            Ok(note) => {
                if let Some(list) = self.list.as_mut().filter(|_| imported.is_some()) {
                    // RG-781 : ceux que le fichier donne. Sans quoi, elle serait enregistrée en clair.
                    list.rename(id, &note.name);
                    list.set_protection(id, note.protection);
                    let is_checked = note.protection.method().is_some();
                    if let Some(files) = self.files.as_ref().filter(|_| is_checked) {
                        // Windows vient de me reconnaître (RG-526).
                        files.unlock(id, ctx.input(|input| input.time));
                    }
                }
                self.add_copy(ctx, id, OpenNote::of(id, note));
            }
            Err(ReadProblem::Locked(method)) if imported.is_some() => {
                self.reading.remove(&id);
                self.list.as_mut().and_then(|list| list.take(id));
                self.opens.locked = imported.map(|path| (path, method));
                self.show_current_tab(ctx);
            }
            Err(problem) => {
                self.reading.remove(&id);
                self.list.as_mut().and_then(|list| list.take(id));
                if imported.is_some() {
                    self.opens.problem = Some(problem);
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
    pub(in crate::tools::notepad::ui) fn has_no_note(&self) -> bool {
        self.list.as_ref().is_some_and(NoteList::is_empty)
    }
}
