//! Les anciens tokens d'une page, du plus récent au plus ancien (RG-118, RG-130, RG-164).
//! Sans egui (RG-19).

use serde::{Deserialize, Serialize};

use super::page::Draft;
use crate::tools::jwt::domain::token;

#[cfg(test)]
#[path = "old_tokens_test.rs"]
mod old_tokens_test;

/// RG-130 : les 20 derniers, dans la limite de 10 Mo.
const MAX_COUNT: usize = 20;
const MAX_SIZE: usize = 10 * 1024 * 1024;
/// RG-164 : assez de lettres pour distinguer deux signatures.
const SHOWN: usize = 8;

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct OldToken {
    /// En secondes depuis 1970.
    pub replaced_at: i64,
    pub draft: Draft,
}

impl OldToken {
    /// RG-164 : la fin du token.
    pub fn end(&self) -> String {
        // Seule la fin compte : inutile de nettoyer un token de 10 Mo à chaque image.
        let letters = self.draft.token.chars().rev();
        let end: Vec<char> = letters
            .filter(|letter| !letter.is_whitespace())
            .take(SHOWN)
            .collect();
        end.into_iter().rev().collect()
    }
}

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct OldTokens(Vec<OldToken>);

impl OldTokens {
    pub fn iter(&self) -> impl ExactSizeIterator<Item = &OldToken> {
        self.0.iter()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Une page vide n'a rien à garder, et le même token n'est pas gardé deux fois de suite.
    pub fn push(&mut self, draft: Draft, now: i64) {
        if draft.is_blank() || self.0.first().is_some_and(|last| last.draft == draft) {
            return;
        }
        let replaced_at = now;
        self.0.insert(0, OldToken { replaced_at, draft });
        self.0.truncate(MAX_COUNT);
        let mut size = 0;
        let fits = |old: &OldToken| {
            size += old.draft.size();
            size <= MAX_SIZE
        };
        let count = self.0.iter().map(fits).take_while(|fits| *fits).count();
        self.0.truncate(count);
    }

    /// Le retire de la liste, pour le remettre en place ou le supprimer.
    pub fn take(&mut self, index: usize) -> Option<Draft> {
        (index < self.0.len()).then(|| self.0.remove(index).draft)
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }
}

/// RG-118 : le même token collé de nouveau, sans modification, n'est pas un autre token.
pub fn is_same_token(draft: &Draft, pasted: &str) -> bool {
    draft.edits.is_none() && token::clean(&draft.token) == token::clean(pasted)
}
