//! Chiffrer une note, retirer son chiffrement, et copier son texte hors de l'historique de Windows (F-85).

use std::{collections::BTreeMap, sync::Arc};

use eframe::egui::Context;

use super::files::loading::DiskEnd;
use crate::{
    system::{
        clipboard,
        windows_identity::{self, AppWindow, Method, Obstacle, Verification},
    },
    tools::notepad::{
        NotepadTool,
        domain::notes::{
            keeping::Failure,
            note_files::{Access, FileState},
            note_index::NoteId,
            protection::Protection,
        },
        texts::Texts,
    },
    ui::components::messages::brief_message::BriefMessage,
};
use identity_check::{IdentityCheck, OtherMethod};
use method_choice::MethodChoice;

pub mod encryption_question;
pub mod identity_check;
pub mod locked_note;
pub mod method_choice;

/// Le temps de lire l'avertissement.
const WARNING_DURATION: f64 = 8.0;

/// Affiche la demande de Windows devant l'appli, et attend ma réponse.
type Ask = dyn Fn(Method, AppWindow, &str) -> Verification + Send + Sync;

/// RG-758 : pourquoi cette méthode ne peut pas servir. Rien si elle le peut.
type FindObstacle = dyn Fn(Method) -> Option<Obstacle> + Send + Sync;

/// Rend faux si la copie a échoué.
type PrivateCopy = Box<dyn Fn(&str) -> bool>;

/// Le chiffrement et l'authentification. Le mode de chaque note est dans la liste.
pub struct Encryption {
    /// RG-526 : la demande de Windows, qu'un test remplace, puis pourquoi elle n'a pas abouti.
    pub ask: Arc<Ask>,
    pub check: Option<IdentityCheck>,
    pub identity_problem: Option<(Method, Verification)>,
    /// RG-758 : un test le remplace aussi.
    pub find_obstacle: Arc<FindObstacle>,
    pub method_choice: Option<MethodChoice>,
    /// RG-764
    pub other_method: Option<OtherMethod>,
    /// Verrouillées, mais pas encore enregistrées, avec l'heure de leur vérification.
    pub locking: BTreeMap<NoteId, f64>,
    /// RG-525
    pub is_refused: bool,
    /// RG-531 : un test la remplace.
    pub copy_private: PrivateCopy,
}

impl Default for Encryption {
    fn default() -> Self {
        Self {
            ask: Arc::new(windows_identity::ask),
            check: None,
            identity_problem: None,
            find_obstacle: Arc::new(windows_identity::obstacle),
            method_choice: None,
            other_method: None,
            locking: BTreeMap::new(),
            is_refused: false,
            copy_private: Box::new(clipboard::copy_private),
        }
    }
}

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
        if protection.method().is_none()
            && self.encryption.locking.remove(&id).is_some()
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
        result: Result<Option<FileState>, Failure>,
    ) -> bool {
        self.is_index_touched = true;
        let Some(list) = &mut self.list else {
            return false;
        };
        match result {
            Ok(file) => {
                // La note a pu être lue juste avant, avec son ancien mode.
                list.set_protection(id, protection);
                if let Some(file) = file {
                    list.saved(id, file);
                    if let Some(note) = self.loaded_note(id) {
                        note.keeping.saved_on(file.modified);
                    }
                }
                // Elle était verrouillée, et ne demande plus rien.
                if !self.is_locked(id) && self.forget_locked_view(id) {
                    self.show_current_tab(ctx);
                }
                false
            }
            // RG-528 : seule la partie chiffrée le disait.
            Err(Failure::Locked(method)) => {
                list.set_protection(id, Protection::with(method));
                false
            }
            Err(failure) => {
                list.set_protection(id, before);
                self.write_failure();
                if failure == Failure::NotEncrypted {
                    self.encryption.is_refused = true;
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
        if is_encrypted && (self.encryption.copy_private)(&text) {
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
