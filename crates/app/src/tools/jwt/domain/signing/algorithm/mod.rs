//! Les algorithmes de signature, et celui qu'annonce un en-tête (RG-80, RG-90). Sans egui (RG-19).

use super::key::KeyType;
use crate::{
    core::worker::{Cancel, Cancelled},
    tools::jwt::domain::token::json::{self, Checked},
};

#[cfg(test)]
#[path = "algorithm_test.rs"]
mod algorithm_test;

const NAME: &str = "alg";
const CRITICAL: &str = "crit";

/// Ceux que l'outil sait signer et vérifier.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Algorithm {
    #[default]
    Hs256,
    Hs384,
    Hs512,
    Rs256,
    Rs384,
    Rs512,
    Ps256,
    Ps384,
    Ps512,
    Es256,
    Es384,
    Es512,
    EdDsa,
    /// RG-91 : sans signature.
    None,
}

/// RG-112 : ce qu'il faut saisir pour signer. Le secret et la clé ont chacun leur place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Needs {
    Nothing,
    Secret,
    Key(KeyType),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hash {
    Sha256,
    Sha384,
    Sha512,
}

/// Ce qui sépare `RS…` de `PS…`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Padding {
    Pkcs1,
    Pss,
}

impl Hash {
    /// En octets.
    fn size(self) -> usize {
        match self {
            Self::Sha256 => 32,
            Self::Sha384 => 48,
            Self::Sha512 => 64,
        }
    }
}

impl Algorithm {
    /// Dans l'ordre de la liste.
    pub const ALL: [Self; 14] = [
        Self::Hs256,
        Self::Hs384,
        Self::Hs512,
        Self::Rs256,
        Self::Rs384,
        Self::Rs512,
        Self::Ps256,
        Self::Ps384,
        Self::Ps512,
        Self::Es256,
        Self::Es384,
        Self::Es512,
        Self::EdDsa,
        Self::None,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Hs256 => "HS256",
            Self::Hs384 => "HS384",
            Self::Hs512 => "HS512",
            Self::Rs256 => "RS256",
            Self::Rs384 => "RS384",
            Self::Rs512 => "RS512",
            Self::Ps256 => "PS256",
            Self::Ps384 => "PS384",
            Self::Ps512 => "PS512",
            Self::Es256 => "ES256",
            Self::Es384 => "ES384",
            Self::Es512 => "ES512",
            Self::EdDsa => "EdDSA",
            Self::None => "none",
        }
    }

    pub fn needs(self) -> Needs {
        match self {
            Self::Hs256 | Self::Hs384 | Self::Hs512 => Needs::Secret,
            Self::Rs256 | Self::Rs384 | Self::Rs512 | Self::Ps256 | Self::Ps384 | Self::Ps512 => {
                Needs::Key(KeyType::Rsa)
            }
            Self::Es256 => Needs::Key(KeyType::P256),
            Self::Es384 => Needs::Key(KeyType::P384),
            Self::Es512 => Needs::Key(KeyType::P521),
            Self::EdDsa => Needs::Key(KeyType::Ed25519),
            Self::None => Needs::Nothing,
        }
    }

    /// RG-87 : la taille demandée par la norme, en octets.
    pub fn minimum_secret(self) -> usize {
        match self {
            Self::Hs256 => 32,
            Self::Hs384 => 48,
            Self::Hs512 => 64,
            _ => 0,
        }
    }

    /// `None` pour un algorithme qui ne signe pas avec une clé RSA.
    pub fn rsa_scheme(self) -> Option<(Padding, Hash)> {
        Some(match self {
            Self::Rs256 => (Padding::Pkcs1, Hash::Sha256),
            Self::Rs384 => (Padding::Pkcs1, Hash::Sha384),
            Self::Rs512 => (Padding::Pkcs1, Hash::Sha512),
            Self::Ps256 => (Padding::Pss, Hash::Sha256),
            Self::Ps384 => (Padding::Pss, Hash::Sha384),
            Self::Ps512 => (Padding::Pss, Hash::Sha512),
            _ => return None,
        })
    }

    /// La plus petite clé RSA où la signature tient, en bits (RFC 8017, 9.1.1 et 9.2). Seules des
    /// clés de 1024 bits ou moins sont concernées.
    pub fn minimum_rsa(self) -> usize {
        match self.rsa_scheme() {
            // 11 octets de remplissage et 19 qui nomment le condensat, puis lui.
            Some((Padding::Pkcs1, hash)) => 8 * (hash.size() + 29) + 1,
            // Le condensat, un sel de la même taille, et 2 octets.
            Some((Padding::Pss, hash)) => 8 * (2 * hash.size() + 1) + 2,
            None => 0,
        }
    }

    /// La norme distingue les majuscules, sauf pour `none` (RG-77).
    pub fn named(name: &str) -> Option<Self> {
        if name.eq_ignore_ascii_case(Self::None.name()) {
            return Some(Self::None);
        }
        Self::ALL.into_iter().find(|known| known.name() == name)
    }
}

/// Ce que dit le champ `alg` d'un en-tête.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Named {
    Known(Algorithm),
    Unsupported,
    Missing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Announced {
    pub algorithm: Named,
    /// RG-82 : l'en-tête contient `crit`.
    pub is_critical: bool,
}

/// Lit un en-tête, même incorrect.
pub fn announced(header: &str, cancel: &Cancel) -> Result<Announced, Cancelled> {
    let mut found = Announced {
        algorithm: Named::Missing,
        is_critical: false,
    };
    if json::check(header, cancel)? != Checked::Object {
        return Ok(found);
    }
    for member in json::inspect(header, &[NAME, CRITICAL], cancel)?.members {
        if member.name == CRITICAL {
            found.is_critical = true;
        } else {
            // Avec un champ en double, le dernier compte (RG-71).
            let known = Algorithm::named(&json::unescape(&member.value));
            found.algorithm = known.map_or(Named::Unsupported, Named::Known);
        }
    }
    Ok(found)
}

/// RG-90 : écrit `alg` dans un en-tête déjà contrôlé, sans toucher au reste.
pub fn write(header: &str, algorithm: Algorithm, cancel: &Cancel) -> Result<String, Cancelled> {
    let value = format!("\"{}\"", algorithm.name());
    json::set_member(header, NAME, &value, cancel)
}

/// RG-110 : l'en-tête d'un token généré.
pub fn new_header(algorithm: Algorithm) -> String {
    format!("{{\"alg\":\"{}\",\"typ\":\"JWT\"}}", algorithm.name())
}
