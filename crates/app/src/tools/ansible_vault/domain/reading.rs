//! L'ouverture d'un vault (F-38), et pourquoi elle échoue. Sans egui (RG-19).

use super::encryption::{Opened, Sealed};
use crate::core::worker::{Cancel, Cancelled};

/// RG-203 : pour un texte clair, et pour le mot de passe.
pub const CLEAR_LIMIT: usize = 1024 * 1024;
/// RG-203 : pour le texte collé dans « Chiffré ». Un vault est quatre fois plus gros que son contenu.
pub const ENCRYPTED_LIMIT: usize = 5 * CLEAR_LIMIT;

/// Pourquoi un vault n'est pas déchiffré.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Problem {
    NotAVault,
    /// RG-181 : leur nombre.
    Several(usize),
    Damaged,
    /// RG-178
    UnsupportedVersion(String),
    UnsupportedCipher(String),
    /// RG-177
    WrongPassword,
}

/// `Debug` seulement pour les tests : un contenu ne doit jamais finir dans un message (RG-15).
#[derive(PartialEq, Eq)]
#[cfg_attr(test, derive(Debug))]
pub enum Content {
    Text(String),
    /// RG-179 : seule la taille est affichée.
    Binary(Vec<u8>),
}

impl Content {
    pub fn as_bytes(&self) -> &[u8] {
        match self {
            Self::Text(text) => text.as_bytes(),
            Self::Binary(bytes) => bytes,
        }
    }
}

/// `password` est déjà sans les espaces autour (RG-195).
pub fn open(
    digits: &str,
    password: &str,
    cancel: &Cancel,
) -> Result<Result<Content, Problem>, Cancelled> {
    let Some(sealed) = Sealed::parse(digits) else {
        return Ok(Err(Problem::Damaged));
    };
    Ok(match sealed.open(password, cancel)? {
        Opened::Content(bytes) => Ok(String::from_utf8(bytes)
            .map_or_else(|error| Content::Binary(error.into_bytes()), Content::Text)),
        Opened::WrongPassword => Err(Problem::WrongPassword),
        Opened::Damaged => Err(Problem::Damaged),
    })
}
