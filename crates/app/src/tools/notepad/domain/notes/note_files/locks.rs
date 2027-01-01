//! Les notes avec PIN : verrouillées tant que Windows ne m'a pas reconnu (RG-526 à RG-528). Le contrôle est
//! ici, là où un contenu est lu, pour qu'aucun chemin ne l'oublie.

use std::{
    collections::BTreeMap,
    sync::{MutexGuard, PoisonError},
};

use super::{NoteFiles, ReadProblem};
use crate::tools::notepad::domain::notes::{note_index::NoteId, protection::Protection};

/// Pourquoi ce contenu peut être lu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    /// Seulement si la note n'est pas verrouillée.
    Usual,
    /// Le PIN vient d'être accepté pour cette seule action (RG-527).
    PinAccepted,
}

impl NoteFiles {
    fn unlocked(&self) -> MutexGuard<'_, BTreeMap<NoteId, f64>> {
        self.unlocked.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// `at` : l'heure du PIN, en secondes.
    pub fn unlock(&self, id: NoteId, at: f64) {
        self.unlocked().insert(id, at);
    }

    pub fn lock(&self, id: NoteId) {
        self.unlocked().remove(&id);
    }

    pub fn unlocked_at(&self, id: NoteId) -> Option<f64> {
        self.unlocked().get(&id).copied()
    }

    pub fn all_unlocked(&self) -> Vec<(NoteId, f64)> {
        self.unlocked().iter().map(|(id, at)| (*id, *at)).collect()
    }

    pub(super) fn check_lock(
        &self,
        id: NoteId,
        protection: Protection,
        access: Access,
    ) -> Result<(), ReadProblem> {
        let is_locked = protection == Protection::Pin
            && access == Access::Usual
            && self.unlocked_at(id).is_none();
        if is_locked {
            Err(ReadProblem::Locked)
        } else {
            Ok(())
        }
    }
}
