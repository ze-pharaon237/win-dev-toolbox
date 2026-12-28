//! L'état de la signature d'un token (RG-76 à RG-82). Sans egui (RG-19).

use super::{
    algorithm::{Algorithm, Announced, Named},
    credentials::Credentials,
    key::KeyProblem,
    secret::SecretProblem,
};
use crate::core::worker::{Cancel, Cancelled};

#[cfg(test)]
#[path = "signature_test.rs"]
mod signature_test;

/// RG-76 : l'état de la signature.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Signature {
    NotVerified,
    Valid,
    Invalid,
    /// RG-106 : le token a changé, pas sa signature.
    Stale,
    /// RG-111 : généré, mais sans secret ni clé privée.
    ToSign,
    /// RG-77 : `alg: none`, ou signature vide.
    Unsigned,
    Impossible(Obstacle),
}

/// Pourquoi une signature ne peut pas être vérifiée.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Obstacle {
    UnsupportedAlgorithm,
    MissingAlgorithm,
    /// RG-82
    Critical,
    Secret(SecretProblem),
    Key(KeyProblem),
}

/// D'où vient le token à juger.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    /// Collé, ou modifié à la main : l'outil ne l'a pas signé.
    Mine,
    /// Produit par l'outil.
    Made,
    /// RG-106 : produit par l'outil, avec la signature du token précédent.
    MadeWithOldSignature,
}

/// L'état de la signature d'un token en trois parties. `input` est le token sans sa signature.
pub fn assess(
    input: &str,
    signature: &str,
    announced: Announced,
    credentials: &Credentials,
    origin: Origin,
    cancel: &Cancel,
) -> Result<Signature, Cancelled> {
    let impossible = |obstacle| Ok(Signature::Impossible(obstacle));
    // RG-77 : aucune clé ne peut rendre un tel token « valide ».
    if announced.algorithm == Named::Known(Algorithm::None) {
        return Ok(Signature::Unsigned);
    }
    if signature.is_empty() && origin == Origin::Mine {
        return Ok(Signature::Unsigned);
    }
    if origin == Origin::MadeWithOldSignature {
        return Ok(Signature::Stale);
    }
    let algorithm = match announced.algorithm {
        Named::Known(algorithm) => algorithm,
        Named::Unsupported => return impossible(Obstacle::UnsupportedAlgorithm),
        Named::Missing => return impossible(Obstacle::MissingAlgorithm),
    };
    if announced.is_critical && origin == Origin::Mine {
        return impossible(Obstacle::Critical);
    }
    let credential = match credentials.for_algorithm(algorithm) {
        Ok(credential) => credential,
        Err(obstacle) => return impossible(obstacle),
    };
    if signature.is_empty() {
        return Ok(Signature::ToSign);
    }
    let Some(credential) = credential else {
        return Ok(Signature::NotVerified);
    };
    Ok(
        if credential.verifies(algorithm, input, signature, cancel)? {
            Signature::Valid
        } else {
            Signature::Invalid
        },
    )
}
