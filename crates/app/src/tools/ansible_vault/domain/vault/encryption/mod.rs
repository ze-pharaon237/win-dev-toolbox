//! Le chiffrement d'un vault, dans les deux sens : le format d'Ansible, avec des bibliothèques reconnues. Sans egui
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
/// Celle qu'utilise Ansible.
const SALT_SIZE: usize = 32;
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
#[derive(Clone)]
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
        let digest = keys.digest_of(&self.content, cancel)?;
        if digest.verify_slice(&self.digest).is_err() {
            return Ok(Opened::WrongPassword);
        }
        let mut content = self.content;
        keys.apply_cipher(&mut content, cancel)?;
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

    fn hmac(&self) -> Hmac<Sha256> {
        Hmac::new_from_slice(&self.digest).expect("HMAC accepts any key size")
    }

    fn cipher(&self) -> Ctr128BE<Aes256> {
        Ctr128BE::new(&self.encryption.into(), &self.start.into())
    }

    /// L'empreinte du contenu chiffré, à comparer ou à écrire.
    fn digest_of(&self, content: &[u8], cancel: &Cancel) -> Result<Hmac<Sha256>, Cancelled> {
        let mut digest = self.hmac();
        for chunk in content.chunks(CHUNK) {
            cancel.check()?;
            digest.update(chunk);
        }
        Ok(digest)
    }

    /// En mode CTR, chiffrer et déchiffrer sont la même opération.
    fn apply_cipher(&self, content: &mut [u8], cancel: &Cancel) -> Result<(), Cancelled> {
        let mut cipher = self.cipher();
        for chunk in content.chunks_mut(CHUNK) {
            cancel.check()?;
            cipher.apply_keystream(chunk);
        }
        Ok(())
    }
}

/// RG-211 : la clé du cache, tirée au hasard. Elle n'existe qu'en mémoire.
pub struct CacheKey(Keys);

impl CacheKey {
    pub fn random() -> Self {
        Self(Keys {
            encryption: random(),
            digest: random(),
            start: random(),
        })
    }

    /// Le début du chiffrement, le contenu chiffré, puis l'empreinte des deux.
    pub fn seal(&self, mut content: Vec<u8>) -> Vec<u8> {
        // Un autre début à chaque fois : deux contenus ne sont jamais chiffrés de la même façon.
        let keys = Keys {
            start: random(),
            ..self.0.clone()
        };
        keys.cipher().apply_keystream(&mut content);
        let mut sealed = Vec::with_capacity(BLOCK_SIZE + content.len() + DIGEST_SIZE);
        sealed.extend_from_slice(&keys.start);
        sealed.extend_from_slice(&content);
        let digest = keys.hmac().chain_update(&sealed).finalize().into_bytes();
        sealed.extend_from_slice(&digest);
        sealed
    }

    /// `None` si le fichier est abîmé, ou chiffré avec une autre clé.
    pub fn open(&self, sealed: &[u8]) -> Option<Vec<u8>> {
        let (inside, digest) = sealed.split_last_chunk::<DIGEST_SIZE>()?;
        let hmac = self.0.hmac().chain_update(inside);
        hmac.verify_slice(digest).ok()?;
        let (start, content) = inside.split_first_chunk::<BLOCK_SIZE>()?;
        let keys = Keys {
            start: *start,
            ..self.0.clone()
        };
        let mut content = content.to_vec();
        keys.cipher().apply_keystream(&mut content);
        Some(content)
    }
}

/// Demandé à Windows.
fn random<const SIZE: usize>() -> [u8; SIZE] {
    let mut bytes = [0; SIZE];
    getrandom::fill(&mut bytes).expect("the system provides random bytes");
    bytes
}

/// RG-183 : un sel au hasard, différent à chaque chiffrement.
pub fn new_salt() -> [u8; SALT_SIZE] {
    random()
}

/// F-39 : les chiffres hexadécimaux d'un nouveau vault, sans sa première ligne.
pub fn encrypt(
    content: &[u8],
    password: &str,
    salt: &[u8],
    cancel: &Cancel,
) -> Result<String, Cancelled> {
    let count = BLOCK_SIZE - content.len() % BLOCK_SIZE;
    let mut padded = Vec::with_capacity(content.len() + count);
    padded.extend_from_slice(content);
    // De 1 à 16 : tient toujours dans un octet.
    padded.resize(content.len() + count, count as u8);
    encrypt_padded(padded, password, salt, cancel)
}

fn encrypt_padded(
    mut content: Vec<u8>,
    password: &str,
    salt: &[u8],
    cancel: &Cancel,
) -> Result<String, Cancelled> {
    let keys = Keys::new(password, salt);
    keys.apply_cipher(&mut content, cancel)?;
    let digest = keys.digest_of(&content, cancel)?.finalize().into_bytes();
    cancel.check()?;
    let parts = [to_hex(salt), to_hex(&digest), to_hex(&content)];
    Ok(to_hex(parts.join("\n").as_bytes()))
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

fn to_hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let digit = |value: u8| char::from(DIGITS[usize::from(value)]);
    bytes
        .iter()
        .flat_map(|byte| [digit(byte >> 4), digit(byte & 15)])
        .collect()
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
