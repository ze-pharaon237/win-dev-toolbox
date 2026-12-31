//! Supprimer une note, l'annuler, la restaurer et l'effacer (F-72, RG-361 à RG-363, RG-418).

use chrono::Local;
use eframe::egui::Context;

use crate::{
    tools::notepad::{
        NotepadTool, OpenNote, Undo,
        domain::notes::{
            keeping::{Failure, Keeping},
            note_index::NoteId,
            note_list::Taken,
            trash,
        },
        texts::Texts,
        ui::{actions::UNDO_DURATION, files::loading::DiskEnd},
    },
    ui::components::messages::brief_message::BriefMessage,
};

/// Une note supprimée, gardée le temps du message et de la réponse du disque.
pub struct Removing {
    taken: Taken,
    /// Avec son historique, si elle était en mémoire.
    note: Option<Box<OpenNote>>,
    /// Le fichier est dans la corbeille.
    is_done: bool,
}

impl Removing {
    pub(in crate::tools::notepad) fn note(&self) -> Option<&OpenNote> {
        self.note.as_deref()
    }

    #[cfg(test)]
    pub(in crate::tools::notepad) fn is_done(&self) -> bool {
        self.is_done
    }
}

impl NotepadTool {
    pub(super) fn remove_note(&mut self, ctx: &Context, id: NoteId, texts: &Texts) {
        // La position, et ce qui vient d'être tapé.
        if self.note.as_ref().is_some_and(|note| note.id == id) {
            self.put_away();
        }
        self.notice_changes(ctx.input(|input| input.time));
        let mut note = self.others.remove(&id);
        let unsaved = note
            .as_ref()
            .filter(|note| note.keeping.is_unsaved())
            .map(|note| self.content(note));
        let Some(list) = &mut self.list else { return };
        let Some(mut taken) = list.take(id) else {
            return;
        };
        let has_file = taken.entry.has_file || taken.entry.has_backup || unsaved.is_some();
        if let Some(note) = &mut note {
            // Le thread enregistre tout avant de la déplacer.
            let saved_at = match unsaved {
                Some(_) => Some(Local::now().timestamp()),
                None => note.keeping.saved_at(),
            };
            note.keeping = Keeping::new(true);
            if let Some(saved_at) = saved_at {
                note.keeping.saved_on(saved_at);
            }
        }
        // RG-458 : ce qu'elle contient va dans le fichier de la note.
        taken.entry.has_file = has_file;
        taken.entry.has_backup = false;
        self.resting.remove(&id);
        self.unreadable.remove(&id);
        // RG-354, RG-418 : jamais modifiée, ou sans corbeille.
        if has_file && self.files.is_some() {
            list.throw_away(taken.entry.clone(), (self.today)());
            self.removing.insert(
                id,
                Removing {
                    taken,
                    note: note.map(Box::new),
                    is_done: false,
                },
            );
            let message = BriefMessage::lasting(ctx, &texts.note_removed, UNDO_DURATION);
            self.undo = Some((message, Undo::Note(id)));
            self.queue(ctx, move |files| {
                DiskEnd::Removed(id, files.remove(id, unsaved.as_ref()))
            });
        }
        self.show_current_tab(ctx);
    }

    pub(in crate::tools::notepad::ui) fn was_removed(
        &mut self,
        ctx: &Context,
        id: NoteId,
        result: Result<(), Failure>,
    ) -> bool {
        self.is_index_touched = true;
        if result.is_ok() {
            if let Some(removing) = self.removing.get_mut(&id) {
                removing.is_done = true;
            }
            return false;
        }
        self.write_failure();
        self.has_failed_action = true;
        self.put_back(ctx, id);
        // RG-357 : son texte n'est peut-être pas dans son fichier. Un nouvel essai dira pourquoi.
        if let Some(note) = self.loaded_note(id) {
            note.keeping.changed(0.0);
        }
        true
    }

    /// « Annuler ».
    pub(in crate::tools::notepad::ui) fn undo_removal(&mut self, ctx: &Context, id: NoteId) {
        // Avant de l'afficher : une note qui n'est pas en mémoire est relue (RG-526).
        self.queue(ctx, move |files| DiskEnd::Restored(id, files.restore(id)));
        self.put_back(ctx, id);
    }

    fn put_back(&mut self, ctx: &Context, id: NoteId) {
        let (Some(list), Some(removing)) = (&mut self.list, self.removing.remove(&id)) else {
            return;
        };
        let was_shown = removing.taken.was_shown;
        list.put_back(removing.taken);
        self.undo
            .take_if(|(_, undo)| matches!(undo, Undo::Note(undone) if *undone == id));
        if let Some(note) = removing.note {
            self.others.insert(id, *note);
        }
        self.is_index_touched = true;
        if was_shown {
            self.show_note(ctx, id);
        }
    }

    /// Le message est parti : plus rien à remettre en place, sauf si le disque n'a pas répondu.
    pub(in crate::tools::notepad::ui) fn forget_removals(&mut self) {
        let undone = match &self.undo {
            Some((_, Undo::Note(id))) => Some(*id),
            _ => None,
        };
        self.removing
            .retain(|id, removing| !removing.is_done || undone == Some(*id));
    }

    // --- Dans la corbeille (RG-362) ---

    pub(super) fn restore_note(&mut self, ctx: &Context, id: NoteId) {
        if let Some(list) = &mut self.list {
            list.restore(id);
            self.is_index_touched = true;
            self.forget_undo(id);
            self.queue(ctx, move |files| DiskEnd::Restored(id, files.restore(id)));
        }
    }

    pub(in crate::tools::notepad::ui) fn was_restored(
        &mut self,
        id: NoteId,
        result: Result<(), Failure>,
    ) -> bool {
        if result.is_ok() {
            return false;
        }
        self.write_failure();
        self.has_failed_action = true;
        self.is_index_touched = true;
        if let Some(note) = self.loaded_note(id) {
            // Encore en mémoire : son fichier sera réécrit.
            note.keeping.changed(0.0);
        } else if let Some(list) = &mut self.list
            && let Some(taken) = list.take(id)
        {
            list.throw_away(taken.entry, (self.today)());
        }
        true
    }

    pub(super) fn erase_notes(&mut self, ctx: &Context, ids: Vec<NoteId>) {
        for id in &ids {
            self.forget_undo(*id);
        }
        self.queue(ctx, move |files| {
            let asked = ids.len();
            let erased = ids.into_iter().filter(|id| files.erase(*id).is_ok());
            DiskEnd::Erased(erased.collect(), asked)
        });
    }

    pub(in crate::tools::notepad::ui) fn were_erased(
        &mut self,
        ids: &[NoteId],
        asked: usize,
    ) -> bool {
        if let Some(list) = &mut self.list {
            for id in ids {
                list.erase(*id);
            }
        }
        self.is_index_touched = true;
        let has_failed = ids.len() < asked;
        if has_failed {
            self.write_failure();
            self.has_failed_action = true;
        }
        has_failed
    }

    /// RG-363 : l'appli peut rester ouverte plusieurs jours.
    pub(super) fn erase_old_notes(&mut self, ctx: &Context) {
        let today = (self.today)();
        let Some(list) = &self.list else { return };
        let removed = list.trash().iter();
        let kept = self.settings.trash_kept;
        let days_left = |removed_on| trash::days_left(removed_on, today, kept);
        let old = removed.filter(|each| days_left(each.removed_on).is_some_and(|days| days <= 0));
        let old: Vec<NoteId> = old.map(|each| each.entry.id).collect();
        if !old.is_empty() {
            self.erase_notes(ctx, old);
        }
    }

    fn forget_undo(&mut self, id: NoteId) {
        self.undo
            .take_if(|(_, undo)| matches!(undo, Undo::Note(undone) if *undone == id));
    }
}
