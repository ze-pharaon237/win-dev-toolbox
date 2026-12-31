//! Ce qui signe et vérifie : le secret ou la clé, selon l'algorithme (RG-80, RG-112). Sans egui (RG-19).

use std::cell::OnceCell;

use hmac::{Hmac, KeyInit, Mac};
use sha2::{Sha256, Sha384, Sha512};

use super::{
    algorithm::{Algorithm, Needs},
    key::{Key, KeyNotes, KeyProblem},
    secret::{Secret, SecretNotes},
    signature::Obstacle,
};
use crate::{
    core::worker::{Cancel, Cancelled},
    tools::jwt::domain::token,
};

#[cfg(test)]
#[path = "credentials_test.rs"]
mod credentials_test;

/// Entre deux contrôles d'annulation (RG-145).
const CHUNK: usize = 64 * 1024;

/// Ce que j'ai saisi. La clé n'est lue que si un algorithme la demande, et une seule fois par calcul.
pub struct Credentials {
    secret: Secret,
    key: OnceCell<Result<Option<Key>, KeyProblem>>,
}

/// Ce qui convient à un algorithme.
pub enum Credential<'a> {
    Secret(Vec<u8>),
    Key(&'a Key),
}

impl From<Secret> for Credentials {
    fn from(secret: Secret) -> Self {
        Self {
            secret,
            key: OnceCell::new(),
        }
    }
}

impl Credentials {
    fn key(&self) -> Result<Option<&Key>, KeyProblem> {
        let read = self.key.get_or_init(|| Key::read(&self.secret.key));
        match read {
            Ok(key) => Ok(key.as_ref()),
            Err(problem) => Err(*problem),
        }
    }

    /// `None` si rien n'est saisi, ou si l'algorithme ne demande rien.
    pub fn for_algorithm(&self, algorithm: Algorithm) -> Result<Option<Credential<'_>>, Obstacle> {
        match algorithm.needs() {
            Needs::Nothing => Ok(None),
            Needs::Secret => {
                let bytes = self.secret.read().map_err(Obstacle::Secret)?;
                Ok(bytes.map(Credential::Secret))
            }
            Needs::Key(expected) => {
                let Some(key) = self.key().map_err(Obstacle::Key)? else {
                    return Ok(None);
                };
                key.check(algorithm, expected).map_err(Obstacle::Key)?;
                Ok(Some(Credential::Key(key)))
            }
        }
    }

    /// Ce qu'il faut dire du secret ou de la clé : seul celui que l'algorithme demande est jugé.
    pub fn notes(&self, algorithm: Algorithm) -> (SecretNotes, KeyNotes) {
        let mut key_notes = KeyNotes::default();
        match algorithm.needs() {
            Needs::Nothing => {}
            Needs::Secret => return (self.secret.notes(algorithm), key_notes),
            Needs::Key(expected) => match self.key() {
                Ok(Some(key)) => {
                    key_notes.summary = Some(key.summary);
                    key_notes.problem = key.check(algorithm, expected).err();
                }
                Ok(None) => {}
                Err(problem) => key_notes.problem = Some(problem),
            },
        }
        (SecretNotes::default(), key_notes)
    }
}

impl Credential<'_> {
    /// La signature d'un texte, ou `None` si ceci ne permet pas de signer (RG-96).
    pub fn sign(
        &self,
        algorithm: Algorithm,
        input: &str,
        cancel: &Cancel,
    ) -> Result<Option<Vec<u8>>, Cancelled> {
        match self {
            Self::Key(key) => key.sign(algorithm, input, cancel),
            Self::Secret(secret) => match algorithm {
                Algorithm::Hs256 => hmac::<Hmac<Sha256>>(secret, input, cancel).map(Some),
                Algorithm::Hs384 => hmac::<Hmac<Sha384>>(secret, input, cancel).map(Some),
                Algorithm::Hs512 => hmac::<Hmac<Sha512>>(secret, input, cancel).map(Some),
                _ => Ok(None),
            },
        }
    }

    /// `signature` est la partie du token telle qu'elle est écrite. Une dernière lettre changée à la
    /// main se voit toujours, même quand elle ne change aucun octet.
    pub fn verifies(
        &self,
        algorithm: Algorithm,
        input: &str,
        signature: &str,
        cancel: &Cancel,
    ) -> Result<bool, Cancelled> {
        match self {
            // Le temps de comparaison n'apprend rien à personne : le secret est déjà à l'écran.
            Self::Secret(_) => {
                let expected = self.sign(algorithm, input, cancel)?.unwrap_or_default();
                Ok(token::encode(&expected, cancel)? == signature)
            }
            Self::Key(key) => {
                let Some(bytes) = token::decode(signature, cancel)? else {
                    return Ok(false);
                };
                Ok(token::encode(&bytes, cancel)? == signature
                    && key.verifies(algorithm, input, &bytes, cancel)?)
            }
        }
    }
}

fn hmac<M: Mac + KeyInit>(
    secret: &[u8],
    input: &str,
    cancel: &Cancel,
) -> Result<Vec<u8>, Cancelled> {
    let mut mac = <M as KeyInit>::new_from_slice(secret).expect("HMAC accepts any key size");
    for chunk in input.as_bytes().chunks(CHUNK) {
        cancel.check()?;
        mac.update(chunk);
    }
    Ok(mac.finalize().into_bytes().to_vec())
}
