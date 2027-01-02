//! Les confirmations de l'outil : ce qui ne s'annule pas, et une note épinglée (RG-361, RG-362, RG-418).

use eframe::egui::Ui;

use crate::{
    tools::notepad::{
        NotepadTool,
        domain::notes::{note_index::NoteId, note_list::NoteList},
        texts::Texts,
    },
    ui::components::dialogs::dialog,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Confirmation {
    RemovePinned(NoteId),
    /// RG-418 : il n'y a pas de corbeille.
    RemoveForGood(NoteId),
    Erase(NoteId),
    EmptyTrash,
    /// RG-539, avec le choix du mode.
    Encrypt(NoteId),
    /// La note est déjà chiffrée.
    AddPin(NoteId),
}

impl NotepadTool {
    pub(in crate::tools::notepad) fn show_confirmation(&mut self, ui: &Ui, texts: &Texts) {
        let (Some(confirmation), Some(list)) = (self.confirmation, &self.list) else {
            return;
        };
        let (title, text, action) = match confirmation {
            Confirmation::RemovePinned(id) => (
                &texts.delete_pinned_title,
                texts.delete_pinned(list.name(id)),
                &texts.common().delete,
            ),
            Confirmation::RemoveForGood(id) => (
                &texts.delete_title,
                texts.delete_for_good(list.name(id)),
                &texts.common().delete,
            ),
            Confirmation::Erase(id) => (
                &texts.erase_title,
                texts.erase_text(removed_name(list, id)),
                &texts.erase,
            ),
            Confirmation::EmptyTrash => (
                &texts.empty_trash_title,
                texts.empty_trash_text(list.trash().len()),
                &texts.empty_trash,
            ),
            Confirmation::Encrypt(id) => {
                return self.show_encryption_question(ui, id, false, texts);
            }
            Confirmation::AddPin(id) => {
                return self.show_encryption_question(ui, id, true, texts);
            }
        };
        let buttons = [
            (true, action.as_str()),
            (false, texts.common().cancel.as_str()),
        ];
        let answer = dialog::show_removal(ui.ctx(), title, buttons, false, |ui| {
            ui.label(text);
        });
        let Some(is_confirmed) = answer else {
            return;
        };
        self.confirmation = None;
        if !is_confirmed {
            return;
        }
        match confirmation {
            Confirmation::RemovePinned(id) | Confirmation::RemoveForGood(id) => {
                self.remove_note(ui.ctx(), id, texts);
            }
            Confirmation::Erase(id) => self.erase_notes(ui.ctx(), vec![id]),
            // Elles ont leur propre fenêtre.
            Confirmation::Encrypt(_) | Confirmation::AddPin(_) => {}
            Confirmation::EmptyTrash => {
                let removed = self.list.iter().flat_map(NoteList::trash);
                let ids = removed.map(|removed| removed.entry.id).collect();
                self.erase_notes(ui.ctx(), ids);
            }
        }
    }
}

fn removed_name(list: &NoteList, id: NoteId) -> &str {
    let removed = list.trash().iter().find(|removed| removed.entry.id == id);
    removed.map_or("", |removed| &removed.entry.name)
}
