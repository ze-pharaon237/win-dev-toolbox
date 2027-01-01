//! Le menu du clic droit sur une note, dans l'un des deux groupes de la liste (RG-352, RG-522).

use eframe::egui::{Button, Response, Ui};

use super::note_actions::NoteAction;
use crate::tools::notepad::{
    domain::notes::{
        note_list::{Entry, Group},
        protection::Protection,
    },
    texts::Texts,
    ui::actions::Action,
};

/// Ce qui est possible pour cette note.
#[derive(Clone, Copy)]
pub struct NoteMenu<'a> {
    pub texts: &'a Texts,
    pub entry: &'a Entry,
    pub is_pinned: bool,
    /// RG-418 : sans dossier modifiable, une épingle ou un chiffrement ne servirait à rien.
    pub has_folder: bool,
    /// RG-526
    pub is_locked: bool,
    /// RG-529 : cette version de Windows sait demander le PIN.
    pub has_pin: bool,
}

impl NoteMenu<'_> {
    pub fn show(self, response: &Response, group: Group, actions: &mut Vec<Action>) {
        let (texts, id) = (self.texts, self.entry.id);
        response.context_menu(|ui| {
            let pin = if self.is_pinned {
                &texts.common().unpin
            } else {
                &texts.common().pin
            };
            // RG-417
            let is_readable = self.entry.is_readable;
            // RG-447
            let is_outside = self.entry.outside.is_some();
            let remove = if is_outside {
                &texts.leave_list
            } else {
                &texts.common().delete
            };
            for (text, is_enabled, action) in [
                (
                    &texts.common().rename,
                    is_readable && !is_outside,
                    NoteAction::StartRenaming(id, group),
                ),
                (
                    &texts.common().duplicate,
                    is_readable,
                    NoteAction::Duplicate(id),
                ),
                (&texts.export, is_readable, NoteAction::Export(id)),
                (pin, self.has_folder, NoteAction::Pin(id, !self.is_pinned)),
            ] {
                item(ui, text, is_enabled, action, actions);
            }
            ui.separator();
            self.show_protections(ui, actions);
            ui.separator();
            item(ui, remove, true, NoteAction::AskToRemove(id), actions);
        });
    }

    /// RG-522
    fn show_protections(self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let (texts, id) = (self.texts, self.entry.id);
        let current = self.entry.protection;
        if current == Protection::Pin {
            let (text, action) = if self.is_locked {
                (&texts.unlock, NoteAction::Unlock(id))
            } else {
                (&texts.lock, NoteAction::Lock(id))
            };
            item(ui, text, self.entry.is_readable, action, actions);
        }
        let encrypt = if current == Protection::Pin {
            &texts.stop_asking_pin
        } else {
            &texts.encrypt
        };
        // Un fichier modifié sur place doit rester lisible par les autres programmes.
        let is_possible = self.has_folder && self.entry.is_readable && self.entry.outside.is_none();
        for (protection, text) in [
            (Protection::Encrypted, encrypt),
            (Protection::Pin, &texts.encrypt_with_pin),
            (Protection::None, &texts.stop_encrypting),
        ] {
            // En clair, « Chiffrer » suffit : sa fenêtre propose les deux modes.
            let is_in_window = current == Protection::None && protection == Protection::Pin;
            if protection == current || is_in_window {
                continue;
            }
            let has_pin = protection != Protection::Pin || self.has_pin;
            let action = NoteAction::AskToProtect(id, protection);
            let response = item(ui, text, is_possible && has_pin, action, actions);
            if !has_pin {
                response.on_disabled_hover_text(&texts.pin_needs_windows_11);
            }
        }
    }
}

fn item(
    ui: &mut Ui,
    text: &str,
    is_enabled: bool,
    action: NoteAction,
    actions: &mut Vec<Action>,
) -> Response {
    let response = ui.add_enabled(is_enabled, Button::new(text));
    if response.clicked() {
        actions.push(Action::Notes(action));
        ui.close();
    }
    response
}
