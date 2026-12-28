//! Les algorithmes de signature, et celui qu'annonce un en-tête (RG-80, RG-90). Sans egui (RG-19).

use super::json::{self, Checked};
use crate::core::worker::{Cancel, Cancelled};

#[cfg(test)]
#[path = "algorithm_test.rs"]
mod algorithm_test;

const NAME: &str = "alg";
const CRITICAL: &str = "crit";

/// Ceux que l'outil sait signer. `RS…`, `PS…`, `ES…` et `EdDSA` arrivent à la livraison 4.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Algorithm {
    #[default]
    Hs256,
    Hs384,
    Hs512,
    /// RG-91 : sans signature.
    None,
}

impl Algorithm {
    /// Dans l'ordre de la liste.
    pub const ALL: [Self; 4] = [Self::Hs256, Self::Hs384, Self::Hs512, Self::None];

    pub fn name(self) -> &'static str {
        match self {
            Self::Hs256 => "HS256",
            Self::Hs384 => "HS384",
            Self::Hs512 => "HS512",
            Self::None => "none",
        }
    }

    /// RG-87 : la taille demandée par la norme, en octets.
    pub fn minimum_secret(self) -> usize {
        match self {
            Self::Hs256 => 32,
            Self::Hs384 => 48,
            Self::Hs512 => 64,
            Self::None => 0,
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
