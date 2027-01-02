//! Les notes avec authentification : verrouillées tant que Windows ne m'a pas reconnu (RG-526 à RG-528). Le contrôle est
//! ici, là où un contenu est lu, pour qu'aucun chemin ne l'oublie.

use std::{
    collections::BTreeMap,
    sync::{MutexGuard, PoisonError},
};

use super::{NoteFiles, ReadProblem};
use crate::{
    system::windows_identity::Method,
    tools::notepad::domain::notes::{note_index::NoteId, protection::Protection},
};

/// Pourquoi ce contenu peut être lu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    /// Seulement si la note n'est pas verrouillée.
    Usual,
    /// Windows vient de me reconnaître, pour cette seule action (RG-527).
    IdentityAccepted,
}

impl NoteFiles {
    fn unlocked(&self) -> MutexGuard<'_, BTreeMap<NoteId, f64>> {
        self.unlocked.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// `at` : l'heure de la vérification, en secondes.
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

    /// La méthode avec laquelle Windows doit d'abord me reconnaître. Rien si la note peut être lue.
    pub(super) fn needed_method(
        &self,
        id: NoteId,
        protection: Protection,
        access: Access,
    ) -> Option<Method> {
        let is_open = access == Access::IdentityAccepted || self.unlocked_at(id).is_some();
        protection.method().filter(|_| !is_open)
    }

    pub(super) fn check_lock(
        &self,
        id: NoteId,
        protection: Protection,
        access: Access,
    ) -> Result<(), ReadProblem> {
        let needed = self.needed_method(id, protection, access);
        needed.map_or(Ok(()), |method| Err(ReadProblem::Locked(method)))
    }
}
