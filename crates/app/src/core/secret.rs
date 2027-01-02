//! Un mot de passe tapé dans l'appli, effacé de la mémoire dès qu'il ne sert plus (RG-769). Sans `Debug` ni
//! `Clone` : il n'existe qu'une fois.

use zeroize::{Zeroize, Zeroizing};

#[cfg(test)]
#[path = "secret_test.rs"]
mod secret_test;

/// En octets. Toute la place est prise d'avance : un texte qui grandit laisserait sinon ses anciennes copies.
const ROOM: usize = 1024;

pub struct Secret(Zeroizing<Vec<u8>>);

impl Default for Secret {
    fn default() -> Self {
        Self(Zeroizing::new(Vec::with_capacity(ROOM)))
    }
}

impl Secret {
    pub fn bytes(&self) -> &[u8] {
        &self.0
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Le nombre de caractères : un point pour chacun.
    pub fn count(&self) -> usize {
        // Le premier octet d'un caractère UTF-8 n'est jamais de la forme 10xxxxxx.
        self.0.iter().filter(|byte| **byte & 0xC0 != 0x80).count()
    }

    /// Sans les caractères de contrôle, comme une fin de ligne collée avec le mot de passe. Ce qui dépasse la
    /// place est refusé en entier : un mot de passe coupé ne se retaperait pas.
    pub fn push(&mut self, text: &str) {
        let letters = || text.chars().filter(|letter| !letter.is_control());
        let size: usize = letters().map(char::len_utf8).sum();
        if self.0.len() + size > ROOM {
            return;
        }
        let mut bytes = [0; 4];
        for letter in letters() {
            self.0
                .extend_from_slice(letter.encode_utf8(&mut bytes).as_bytes());
        }
        bytes.zeroize();
    }

    /// Retire le dernier caractère.
    pub fn pop(&mut self) {
        while let Some(byte) = self.0.pop() {
            if byte & 0xC0 != 0x80 {
                break;
            }
        }
    }

    pub fn clear(&mut self) {
        // Efface aussi la place inutilisée, et la garde.
        self.0.zeroize();
    }
}

impl PartialEq for Secret {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}
