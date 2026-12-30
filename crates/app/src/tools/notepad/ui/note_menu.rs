//! Le menu du clic droit sur une note, dans la liste ou sur son onglet (RG-352).

use eframe::egui::{Button, Response};

use super::{actions::Action, note_actions::NoteAction, renaming::NamePlace};
use crate::tools::notepad::{domain::note_list::Entry, texts::Texts};

/// Ce qui est possible pour cette note.
#[derive(Clone, Copy)]
pub struct NoteMenu<'a> {
    pub texts: &'a Texts,
    pub entry: &'a Entry,
    pub is_pinned: bool,
    /// RG-418 : sans dossier modifiable, une épingle ne servirait à rien.
    pub can_pin: bool,
}

impl NoteMenu<'_> {
    pub fn show(self, response: &Response, place: NamePlace, actions: &mut Vec<Action>) {
        let (texts, id) = (self.texts, self.entry.id);
        response.context_menu(|ui| {
            let pin = if self.is_pinned {
                &texts.unpin
            } else {
                &texts.pin
            };
            // RG-417
            let is_readable = self.entry.is_readable;
            for (text, is_enabled, action) in [
                (
                    &texts.rename,
                    is_readable,
                    NoteAction::StartRenaming(id, place),
                ),
                (&texts.duplicate, is_readable, NoteAction::Duplicate(id)),
                (pin, self.can_pin, NoteAction::Pin(id, !self.is_pinned)),
                (&texts.delete, true, NoteAction::AskToRemove(id)),
            ] {
                if ui.add_enabled(is_enabled, Button::new(text)).clicked() {
                    actions.push(Action::Notes(action));
                    ui.close();
                }
            }
        });
    }
}
