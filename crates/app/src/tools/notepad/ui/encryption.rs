//! Chiffrer une note, retirer son chiffrement, et copier son texte hors de l'historique de Windows (F-85).

use eframe::egui::Context;

use super::loading::DiskEnd;
use crate::{
    tools::notepad::{
        NotepadTool,
        domain::{
            keeping::Failure, note_files::Access, note_index::NoteId, protection::Protection,
        },
        texts::Texts,
    },
    ui::components::brief_message::BriefMessage,
};

/// Le temps de lire l'avertissement.
const WARNING_DURATION: f64 = 8.0;

impl NotepadTool {
    /// RG-522
    pub(super) fn protect_note(
        &mut self,
        ctx: &Context,
        id: NoteId,
        protection: Protection,
        access: Access,
    ) {
        let Some(list) = &mut self.list else { return };
        let before = list.protection(id);
        if before == protection {
            return;
        }
        // Dès maintenant : tout ce qui sera écrit ensuite suit ce mode.
        list.set_protection(id, protection);
        // Son texte attendait peut-être d'être enregistré, déjà verrouillé.
        if protection != Protection::Pin
            && self.locking.remove(&id).is_some()
            && self.forget_locked_view(id)
        {
            self.show_current_tab(ctx);
        }
        let now = ctx.input(|input| input.time);
        let has_folder = self.files.is_some();
        let mut is_open = false;
        if let Some(note) = self.loaded_note(id) {
            is_open = note.keeping.is_manual() && note.keeping.has_file();
            if !is_open {
                note.changed(now, has_folder);
                if !note.keeping.is_manual() {
                    // RG-525 : après un refus, la barre du bas dit que rien n'est enregistré.
                    note.keeping.ask();
                }
                return;
            }
        }
        // RG-524 : avec l'enregistrement manuel, mes changements attendent toujours.
        self.queue(ctx, move |files| DiskEnd::Protected {
            id,
            modes: [before, protection],
            result: files.protect(id, protection, is_open, access),
        });
    }

    pub(super) fn was_protected(
        &mut self,
        ctx: &Context,
        id: NoteId,
        [before, protection]: [Protection; 2],
        result: Result<Option<i64>, Failure>,
    ) -> bool {
        self.is_index_touched = true;
        let Some(list) = &mut self.list else {
            return false;
        };
        match result {
            Ok(modified) => {
                // La note a pu être lue juste avant, avec son ancien mode.
                list.set_protection(id, protection);
                if let Some(modified) = modified {
                    list.saved(id, modified);
                    if let Some(note) = self.loaded_note(id) {
                        note.keeping.saved_on(modified);
                    }
                }
                // Elle était verrouillée, et ne demande plus le PIN.
                if !self.is_locked(id) && self.forget_locked_view(id) {
                    self.show_current_tab(ctx);
                }
                false
            }
            // RG-528 : seule la partie chiffrée le disait.
            Err(Failure::Locked) => {
                list.set_protection(id, Protection::Pin);
                false
            }
            Err(failure) => {
                list.set_protection(id, before);
                self.write_failure();
                if failure == Failure::NotEncrypted {
                    self.is_encryption_refused = true;
                } else {
                    self.has_failed_action = true;
                }
                true
            }
        }
    }

    /// RG-531 : quel que soit le bouton ou le raccourci qui a copié ce texte.
    pub(in crate::tools::notepad) fn copy(&mut self, ctx: &Context, text: String, texts: &Texts) {
        let shown = self.note.as_ref().zip(self.list.as_ref());
        let is_encrypted =
            shown.is_some_and(|(note, list)| list.protection(note.id).is_encrypted());
        if is_encrypted && (self.copy_private)(&text) {
            return;
        }
        ctx.copy_text(text);
        if is_encrypted {
            // Comme RG-218 : la copie a lieu, et je suis prévenu.
            let message = BriefMessage::lasting(ctx, &texts.ordinary_copy, WARNING_DURATION);
            self.message = Some(message);
        }
    }
}
