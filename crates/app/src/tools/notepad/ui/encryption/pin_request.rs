//! Demander le PIN de Windows, puis faire ce que je voulais (RG-526, RG-527, RG-529).

use std::{
    sync::{
        Arc,
        mpsc::{self, Receiver, TryRecvError},
    },
    thread,
};

use eframe::egui::Context;

use crate::{
    system::windows_pin::{self, Verification},
    tools::notepad::{
        NotepadTool,
        domain::notes::{note_files::Access, note_index::NoteId, protection::Protection},
        texts::Texts,
    },
};

/// Ce que je voulais faire.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AfterPin {
    Show,
    Export,
    Duplicate,
    Protect(Protection),
}

/// La demande affichée par Windows.
pub struct PinRequest {
    id: NoteId,
    then: AfterPin,
    answer: Receiver<Verification>,
}

impl NotepadTool {
    /// Tout de suite si la note n'est pas verrouillée. Retirer le PIN le demande toujours (RG-527). Le mettre
    /// aussi : une note ne doit pas se verrouiller sur un PIN qui n'existe pas (RG-529).
    pub(in crate::tools::notepad::ui) fn with_pin(
        &mut self,
        ctx: &Context,
        id: NoteId,
        then: AfterPin,
        texts: &Texts,
    ) {
        let current = self.list.as_ref().map(|list| list.protection(id));
        let changes_pin = matches!(then, AfterPin::Protect(protection)
            if protection == Protection::Pin || current == Some(Protection::Pin));
        if self.is_locked(id) || changes_pin {
            self.ask_for_pin(ctx, id, then, texts);
        } else {
            self.after_pin(ctx, id, then, Access::Usual, texts);
        }
    }

    fn ask_for_pin(&mut self, ctx: &Context, id: NoteId, then: AfterPin, texts: &Texts) {
        // Windows affiche déjà une demande.
        let Some(list) = self.list.as_ref().filter(|_| self.encryption.pin.is_none()) else {
            return;
        };
        let message = texts.pin_message(list.name(id));
        let window = windows_pin::active_window();
        let ask = Arc::clone(&self.encryption.ask_pin);
        let (sender, answer) = mpsc::channel();
        self.encryption.pin = Some(PinRequest { id, then, answer });
        let ctx = ctx.clone();
        // ADR 0053 : pas dans le thread de l'outil, qui doit pouvoir enregistrer pendant ce temps.
        thread::spawn(move || {
            let _ = sender.send(ask(window, &message));
            ctx.request_repaint();
        });
    }

    /// À chaque image de l'outil.
    pub(in crate::tools::notepad) fn follow_pin(&mut self, ctx: &Context, texts: &Texts) {
        let Some(request) = &self.encryption.pin else {
            return;
        };
        let answer = match request.answer.try_recv() {
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => Verification::Unavailable,
            Ok(answer) => answer,
        };
        let (id, then) = (request.id, request.then);
        self.encryption.pin = None;
        // Elle a pu être supprimée entre-temps.
        if self.list.as_ref().is_none_or(|list| list.get(id).is_none()) {
            return;
        }
        match answer {
            Verification::Accepted => self.after_pin(ctx, id, then, Access::PinAccepted, texts),
            Verification::Cancelled => {}
            problem => self.encryption.pin_problem = Some(problem),
        }
        self.focus_note();
    }

    fn after_pin(
        &mut self,
        ctx: &Context,
        id: NoteId,
        then: AfterPin,
        access: Access,
        texts: &Texts,
    ) {
        match then {
            AfterPin::Show => {
                self.unlock(ctx, id);
                self.show_note(ctx, id);
            }
            AfterPin::Export => self.ask_to_export(id, access),
            AfterPin::Duplicate => self.duplicate_note(ctx, id, texts, access),
            AfterPin::Protect(protection) => {
                if protection == Protection::Pin {
                    self.unlock(ctx, id);
                }
                self.protect_note(ctx, id, protection, access);
                self.focus_note();
            }
        }
    }

    fn unlock(&mut self, ctx: &Context, id: NoteId) {
        if let Some(files) = &self.files {
            files.unlock(id, ctx.input(|input| input.time));
        }
        // Son texte est peut-être encore en mémoire, le temps d'être enregistré.
        self.encryption.locking.remove(&id);
        self.forget_locked_view(id);
        self.searches.everywhere.search_again();
    }

    /// RG-526
    pub(in crate::tools::notepad) fn is_locked(&self, id: NoteId) -> bool {
        let list = self.list.as_ref();
        let asks_pin = list.is_some_and(|list| list.protection(id) == Protection::Pin);
        let files = self.files.as_ref();
        asks_pin && files.is_none_or(|files| files.unlocked_at(id).is_none())
    }
}
