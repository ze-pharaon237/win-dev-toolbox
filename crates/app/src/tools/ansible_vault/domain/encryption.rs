//! Le déchiffrement d'un vault : le format d'Ansible, avec des bibliothèques reconnues. Sans egui
//! (RG-19).
//!
//! Le contenu est écrit deux fois en hexadécimal. À l'intérieur, trois lignes : le sel, l'empreinte,
//! puis le texte chiffré.

use aes::Aes256;
use ctr::{
    Ctr128BE,
    cipher::{KeyIvInit, StreamCipher},
};
use hmac::{Hmac, KeyInit, Mac};
use pbkdf2::pbkdf2_hmac;
use sha2::Sha256;

use crate::core::worker::{Cancel, Cancelled};

#[cfg(test)]
#[path = "encryption_test.rs"]
pub mod encryption_test;

/// Imposé par le format : un calcul lent, pour gêner celui qui devine un mot de passe.
const ROUNDS: u32 = 10_000;
const KEY_SIZE: usize = 32;
/// Un texte est complété jusqu'à un multiple de cette taille.
const BLOCK_SIZE: usize = 16;
const DIGEST_SIZE: usize = 32;
/// RG-145 : entre deux contrôles de l'annulation, en octets.
const CHUNK: usize = 64 * 1024;

/// Un vault lu, pas encore ouvert.
pub struct Sealed {
    salt: Vec<u8>,
    digest: Vec<u8>,
    content: Vec<u8>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Opened {
    Content(Vec<u8>),
    /// RG-177 : l'empreinte ne correspond pas.
    WrongPassword,
    /// L'empreinte est bonne, mais la fin du texte n'est pas celle du format.
    Damaged,
}

/// Les trois clés tirées du mot de passe et du sel.
struct Keys {
    encryption: [u8; KEY_SIZE],
    digest: [u8; KEY_SIZE],
    start: [u8; BLOCK_SIZE],
}

impl Sealed {
    /// `None` si le vault est coupé ou abîmé.
    pub fn parse(digits: &str) -> Option<Self> {
        let inside = from_hex(digits.as_bytes())?;
        let mut parts = inside.split(|byte| *byte == b'\n').map(from_hex);
        let sealed = Self {
            salt: parts.next()??,
            digest: parts.next()??,
            content: parts.next()??,
        };
        let is_complete = parts.next().is_none()
            && !sealed.salt.is_empty()
            && sealed.digest.len() == DIGEST_SIZE
            && !sealed.content.is_empty()
            && sealed.content.len().is_multiple_of(BLOCK_SIZE);
        is_complete.then_some(sealed)
    }

    /// RG-177 : l'empreinte est contrôlée avant de déchiffrer quoi que ce soit.
    pub fn open(self, password: &str, cancel: &Cancel) -> Result<Opened, Cancelled> {
        let keys = Keys::new(password, &self.salt);
        cancel.check()?;
        let mut digest =
            Hmac::<Sha256>::new_from_slice(&keys.digest).expect("HMAC accepts any key size");
        for chunk in self.content.chunks(CHUNK) {
            cancel.check()?;
            digest.update(chunk);
        }
        if digest.verify_slice(&self.digest).is_err() {
            return Ok(Opened::WrongPassword);
        }
        let mut content = self.content;
        let mut cipher = Ctr128BE::<Aes256>::new(&keys.encryption.into(), &keys.start.into());
        for chunk in content.chunks_mut(CHUNK) {
            cancel.check()?;
            cipher.apply_keystream(chunk);
        }
        let Some(length) = length_without_padding(&content) else {
            return Ok(Opened::Damaged);
        };
        content.truncate(length);
        Ok(Opened::Content(content))
    }
}

impl Keys {
    fn new(password: &str, salt: &[u8]) -> Self {
        let mut bytes = [0; 2 * KEY_SIZE + BLOCK_SIZE];
        pbkdf2_hmac::<Sha256>(password.as_bytes(), salt, ROUNDS, &mut bytes);
        let mut keys = Self {
            encryption: [0; KEY_SIZE],
            digest: [0; KEY_SIZE],
            start: [0; BLOCK_SIZE],
        };
        let (encryption, rest) = bytes.split_at(KEY_SIZE);
        let (digest, start) = rest.split_at(KEY_SIZE);
        keys.encryption.copy_from_slice(encryption);
        keys.digest.copy_from_slice(digest);
        keys.start.copy_from_slice(start);
        keys
    }
}

/// Le format ajoute de 1 à 16 octets, qui valent tous leur nombre.
fn length_without_padding(content: &[u8]) -> Option<usize> {
    let count = usize::from(*content.last()?);
    let length = content.len().checked_sub(count)?;
    let is_valid = (1..=BLOCK_SIZE).contains(&count)
        && content[length..]
            .iter()
            .all(|byte| usize::from(*byte) == count);
    is_valid.then_some(length)
}

/// Majuscules et minuscules sont acceptées (RG-175).
fn from_hex(digits: &[u8]) -> Option<Vec<u8>> {
    let value = |digit: u8| char::from(digit).to_digit(16);
    let (pairs, []) = digits.as_chunks::<2>() else {
        return None;
    };
    pairs
        .iter()
        .map(|[high, low]| u8::try_from(value(*high)? * 16 + value(*low)?).ok())
        .collect()
}
