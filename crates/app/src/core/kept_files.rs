//! Ce qu'un outil sait de ses propres fichiers, pour les emporter sur un autre PC (F-101, F-102). RG-18 :
//! l'appli ne connaît aucun outil en particulier. Sans egui (RG-19).

use std::{io, path::Path};

use crate::system::windows_identity::Method;

/// Un fichier est désigné par son chemin dans le dossier de l'appli, comme `session/notes/1.ngbmd`.
pub trait KeptFiles: Send + Sync {
    fn owns(&self, name: &str) -> bool;

    /// RG-774 : à compter dans la confirmation.
    fn is_note(&self, _name: &str) -> bool {
        false
    }

    /// RG-770, RG-771 : ce fichier est chiffré avec le compte Windows, et illisible ailleurs.
    fn sealing(&self, _name: &str, _path: &Path) -> Option<Sealing> {
        None
    }

    /// Son contenu, lisible par un autre compte. Rien s'il se copie tel quel. Jamais écrit sur le disque.
    fn take_out(
        &self,
        _name: &str,
        _path: &Path,
        _keeps_encryption: bool,
    ) -> io::Result<Option<TakenOut>> {
        Ok(None)
    }

    /// RG-776 : chiffre de nouveau ce que `take_out` a rendu. Rien si Windows refuse.
    fn put_back(&self, _name: &str, _content: Vec<u8>) -> Option<Vec<u8>> {
        None
    }

    /// Une fois tous les fichiers remis dans `root`, avant qu'ils ne remplacent les anciens.
    fn arrange(&self, _root: &Path) -> io::Result<()> {
        Ok(())
    }

    /// Ses dossiers de `.cache/` qui parlent des anciennes données : elles ne sont plus là après une
    /// restauration (RG-774).
    fn old_caches(&self) -> &'static [&'static str] {
        &[]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sealing {
    /// Windows doit d'abord me reconnaître.
    pub method: Option<Method>,
}

pub struct TakenOut {
    pub content: Vec<u8>,
    /// À chiffrer de nouveau à la restauration.
    pub is_sealed: bool,
}
