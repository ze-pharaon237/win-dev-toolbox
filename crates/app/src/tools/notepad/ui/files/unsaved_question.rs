//! Les notes qui attendent que je les enregistre : la question en fermant un onglet, et ce que devient ma
//! réponse, ici comme à la fermeture de l'appli (RG-457).

use eframe::egui::{Context, Ui};

use super::loading::DiskEnd;
use crate::{
    tools::notepad::{
        NotepadTool, OpenNote, View, domain::notes::note_index::NoteId, texts::Texts,
    },
    ui::components::dialogs::dialog,
};

/// L'onglet que je veux fermer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnsavedQuestion {
    id: NoteId,
    /// RG-447 : le fichier quittera aussi la liste.
    is_leaving: bool,
}

#[derive(Clone, Copy)]
enum Choice {
    Save,
    Discard,
    Cancel,
}

impl OpenNote {
    /// Un texte tapé puis effacé, jamais enregistré, ne vaut pas une question.
    pub(in crate::tools::notepad) fn is_worth_keeping(&self) -> bool {
        let is_empty = match &self.view {
            View::Source(_) => self.shown_editing().text().size() == 0,
            _ => self.editing.text().is_empty(),
        };
        self.keeping.has_file() || !is_empty
    }
}

impl NotepadTool {
    /// En mémoire ou non, dans l'ordre de la liste.
    pub(in crate::tools::notepad) fn waiting_notes(&self) -> Vec<NoteId> {
        let entries = self.list.iter().flat_map(|list| list.iter());
        let waiting = entries.filter(|entry| {
            let note = self.loaded().find(|note| note.id == entry.id);
            note.map_or(entry.has_backup, |note| note.keeping.is_waiting_for_me())
        });
        waiting.map(|entry| entry.id).collect()
    }

    /// Celles dont il faut me parler. Les autres peuvent disparaître sans rien dire.
    pub(in crate::tools::notepad) fn is_question_needed(&self, id: NoteId) -> bool {
        let note = self.loaded().find(|note| note.id == id);
        note.is_none_or(OpenNote::is_worth_keeping)
    }

    /// Rend vrai si l'onglet doit attendre ma réponse.
    pub(in crate::tools::notepad::ui) fn ask_before_closing_tab(
        &mut self,
        ctx: &Context,
        id: NoteId,
        is_leaving: bool,
    ) -> bool {
        self.notice_changes(ctx.input(|input| input.time));
        if !self.waiting_notes().contains(&id) {
            return false;
        }
        if self.is_question_needed(id) {
            self.unsaved_question = Some(UnsavedQuestion { id, is_leaving });
            return true;
        }
        self.discard(ctx, id);
        false
    }

    pub(in crate::tools::notepad) fn show_unsaved_question(&mut self, ui: &Ui, texts: &Texts) {
        let (Some(question), Some(list)) = (self.unsaved_question, &self.list) else {
            return;
        };
        let UnsavedQuestion { id, is_leaving } = question;
        let buttons = [
            (Choice::Save, &*texts.common().save),
            (Choice::Discard, &*texts.common().do_not_save),
            (Choice::Cancel, &*texts.common().cancel),
        ];
        let text = texts.unsaved_text(list.name(id));
        let title = &texts.common().save_question;
        let ctx = ui.ctx();
        let answer = dialog::show(ctx, title, buttons, Choice::Cancel, |ui| {
            ui.label(text);
        });
        let Some(choice) = answer else { return };
        self.unsaved_question = None;
        match choice {
            Choice::Save => self.save_waiting(ctx, id),
            Choice::Discard => self.discard(ctx, id),
            Choice::Cancel => {
                if let Some(note) = &mut self.note {
                    note.take_focus();
                }
                return;
            }
        }
        if is_leaving {
            self.leave_now(ctx, id);
        } else {
            self.close_tab_now(ctx, id);
        }
    }

    /// « Enregistrer ».
    pub(super) fn save_waiting(&mut self, ctx: &Context, id: NoteId) {
        if self.loaded_note(id).is_some() {
            self.save(ctx, id);
        } else {
            self.queue(ctx, move |files| DiskEnd::Saved(id, files.save_backup(id)));
        }
    }

    /// « Ne pas enregistrer » : le fichier reste tel qu'il était. Une note sans fichier disparaît.
    pub(super) fn discard(&mut self, ctx: &Context, id: NoteId) {
        if self.note.as_ref().is_some_and(|note| note.id == id) {
            self.put_away();
        }
        self.others.remove(&id);
        // L'historique mènerait à ce que je viens de refuser.
        self.resting.remove(&id);
        if let Some(list) = &mut self.list {
            list.set_backup(id, false);
            if list.get(id).is_some_and(|entry| !entry.has_file) {
                list.take(id);
            }
        }
        self.is_index_touched = true;
        self.queue(ctx, move |files| {
            files.forget_backup(id);
            DiskEnd::BackupForgotten(id)
        });
    }
}
