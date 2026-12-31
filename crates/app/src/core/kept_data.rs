//! Ce qu'un outil garde en mémoire et peut perdre sans risque (RG-620 à RG-625). Sans affichage.

use crate::core::i18n::Language;

/// Une ligne du panneau « Mémoire ».
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeptData {
    /// Son nom pour l'outil, qui le reçoit quand elle est à vider.
    pub key: &'static str,
    pub name: &'static str,
    /// RG-623 : ce qui est perdu en la vidant.
    pub loss: &'static str,
    /// À peu près. À 0, elle n'est pas montrée.
    pub bytes: usize,
}

/// L'historique de `Ctrl` + `Z`, que plusieurs outils ont.
pub const UNDO_HISTORY: &str = "undo_history";

pub fn undo_history(language: Language, bytes: usize) -> KeptData {
    let texts = &language.texts().memory;
    KeptData {
        key: UNDO_HISTORY,
        name: &texts.undo_history,
        loss: &texts.undo_history_loss,
        bytes,
    }
}
