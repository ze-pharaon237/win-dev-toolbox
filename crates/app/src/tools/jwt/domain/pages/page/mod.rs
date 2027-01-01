//! Une page : son token, ses modifications, sa clé et ses anciens tokens (RG-115, RG-122). C'est
//! aussi le contenu de son fichier (RG-131). RG-28 : ce qui n'est pas déclaré ici n'est jamais gardé.
//! Sans egui (RG-19).

use serde::{Deserialize, Serialize};

use super::old_tokens::OldTokens;
use crate::tools::jwt::domain::{
    analysis::ContentKind,
    signing::secret::Secret,
    token::dates::{Period, Validity},
};

#[cfg(test)]
#[path = "page_test.rs"]
mod page_test;

/// Un token avec ses modifications. Sans la clé, qui appartient à la page.
#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Draft {
    pub token: String,
    /// RG-104 : le token collé, tel quel.
    pub original: Option<String>,
    /// `None` : l'en-tête et le contenu sont à lire dans le token.
    pub edits: Option<Edits>,
}

/// Le JSON modifié à la main, même inachevé : le token le suit (RG-89).
#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Edits {
    /// Le token dont vient ce JSON. Vide pour un token généré.
    pub base: String,
    pub is_base_signed_here: bool,
    pub header: String,
    pub content: String,
    pub kind: ContentKind,
}

fn is_blank(text: &str) -> bool {
    text.trim_start().is_empty()
}

impl Draft {
    pub fn is_blank(&self) -> bool {
        let has_no_json = |edits: &Edits| is_blank(&edits.header) && is_blank(&edits.content);
        is_blank(&self.token) && self.edits.as_ref().is_none_or(has_no_json)
    }

    /// Sa place, en octets (RG-130).
    pub fn size(&self) -> usize {
        let edits = self.edits.as_ref().map_or(0, |edits| {
            edits.base.len() + edits.header.len() + edits.content.len()
        });
        self.token.len() + self.original.as_ref().map_or(0, String::len) + edits
    }

    /// RG-122, RG-123 : la clé d'un token généré n'a pas été gardée. Il devient son propre point de
    /// départ : sans cela, il perdrait sa signature à la réouverture (RG-111).
    pub fn survive_without_secret(&mut self) {
        if let Some(edits) = &mut self.edits
            && edits.base.is_empty()
            && !self.token.is_empty()
            && !self.token.ends_with('.')
        {
            self.token.clone_into(&mut edits.base);
            edits.is_base_signed_here = true;
        }
    }
}

/// RG-143 : mes choix avec les cadenas.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Locks {
    pub token: Option<bool>,
    pub header: Option<bool>,
    pub content: Option<bool>,
}

/// RG-117, RG-141 : ce que la liste montre d'une page, sans l'ouvrir.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Summary {
    /// Vrai si la page contient quelque chose à perdre (RG-121).
    pub has_text: bool,
    /// RG-120
    pub has_old_tokens: bool,
    /// `None` si l'en-tête n'annonce pas un algorithme connu.
    pub algorithm: Option<String>,
    /// `None` si le contenu ne dit rien de sa durée.
    pub period: Option<Period>,
}

impl Summary {
    pub fn validity(&self, now: i64) -> Option<Validity> {
        self.period.map(|period| period.validity(now))
    }
}

/// Sans `Debug` : elle contient une clé.
#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Page {
    pub name: String,
    pub is_pinned: bool,
    pub summary: Summary,
    pub draft: Draft,
    /// Celui de la liste, quand l'en-tête ne dit rien.
    pub algorithm: Option<String>,
    pub locks: Locks,
    /// RG-158 : le contenu `{}` vient de l'outil.
    pub has_placeholder: bool,
    /// RG-123 : absent si les secrets ne sont pas gardés.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secret: Option<Secret>,
    pub old_tokens: OldTokens,
}

impl Page {
    pub fn new(name: String) -> Self {
        Self {
            name,
            ..Self::default()
        }
    }
}
