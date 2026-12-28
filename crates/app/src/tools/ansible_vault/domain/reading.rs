//! La lecture d'un vault, du texte collé au texte clair (F-38). C'est le calcul du thread de l'outil
//! (RG-144). Sans egui (RG-19).

use super::{
    encryption::{Opened, Sealed},
    password,
    pasted_text::{self, Pasted},
};
use crate::core::worker::{Cancel, Cancelled};

#[cfg(test)]
#[path = "reading_test.rs"]
mod reading_test;

/// RG-203 : pour un texte clair, et pour le mot de passe.
pub const CLEAR_LIMIT: usize = 1024 * 1024;
/// RG-203 : pour le texte collé dans « Chiffré ». Un vault est quatre fois plus gros que son contenu.
pub const ENCRYPTED_LIMIT: usize = 5 * CLEAR_LIMIT;

/// Pas de `Debug` : ces textes ne doivent jamais finir dans un message (RG-15).
pub struct Request {
    pub encrypted: String,
    pub password: String,
}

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

/// `Debug` seulement pour les tests, pour la même raison que `Request`.
#[derive(Default, PartialEq, Eq)]
#[cfg_attr(test, derive(Debug))]
pub enum Reading {
    /// Rien à lire.
    #[default]
    Nothing,
    MissingPassword,
    Text(String),
    /// RG-179 : seule la taille est connue de l'interface.
    Binary(usize),
    Failed(Problem),
}

#[derive(Default, PartialEq, Eq)]
#[cfg_attr(test, derive(Debug))]
pub struct Report {
    pub reading: Reading,
    /// RG-182
    pub is_folded: bool,
}

pub fn run(request: Request, cancel: &Cancel) -> Result<Report, Cancelled> {
    if request.encrypted.trim().is_empty() {
        return Ok(Report::default());
    }
    let Pasted { digits, is_folded } = match pasted_text::find(&request.encrypted) {
        Ok(pasted) => pasted,
        Err(problem) => {
            return Ok(Report {
                reading: Reading::Failed(problem),
                is_folded: false,
            });
        }
    };
    cancel.check()?;
    let reading = read(&digits, password::clean(&request.password), cancel)?;
    Ok(Report { reading, is_folded })
}

/// Un vault abîmé est signalé même sans mot de passe : il ne servirait à rien de le saisir.
fn read(digits: &str, password: &str, cancel: &Cancel) -> Result<Reading, Cancelled> {
    let Some(sealed) = Sealed::parse(digits) else {
        return Ok(Reading::Failed(Problem::Damaged));
    };
    if password.is_empty() {
        return Ok(Reading::MissingPassword);
    }
    Ok(match sealed.open(password, cancel)? {
        Opened::Content(bytes) => match String::from_utf8(bytes) {
            Ok(text) => Reading::Text(text),
            Err(error) => Reading::Binary(error.as_bytes().len()),
        },
        Opened::WrongPassword => Reading::Failed(Problem::WrongPassword),
        Opened::Damaged => Reading::Failed(Problem::Damaged),
    })
}
