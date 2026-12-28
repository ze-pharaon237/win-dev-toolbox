//! Signer un token, vérifier sa signature et nommer son état (RG-76 à RG-82). Sans egui (RG-19).

use hmac::{Hmac, KeyInit, Mac};
use sha2::{Sha256, Sha384, Sha512};

use super::{
    algorithm::{Algorithm, Announced, Named},
    secret::{Secret, SecretProblem},
    token,
};
use crate::core::worker::{Cancel, Cancelled};

#[cfg(test)]
#[path = "signature_test.rs"]
mod signature_test;

/// Entre deux contrôles d'annulation.
const CHUNK: usize = 64 * 1024;

/// RG-76 : l'état de la signature.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Signature {
    NotVerified,
    Valid,
    Invalid,
    /// RG-106 : le token a changé, pas sa signature.
    Stale,
    /// RG-111 : généré, mais sans secret.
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

/// La signature d'un texte, ou `None` pour `none`.
pub fn sign(
    algorithm: Algorithm,
    secret: &[u8],
    input: &str,
    cancel: &Cancel,
) -> Result<Option<Vec<u8>>, Cancelled> {
    Ok(match algorithm {
        Algorithm::Hs256 => Some(hmac::<Hmac<Sha256>>(secret, input, cancel)?),
        Algorithm::Hs384 => Some(hmac::<Hmac<Sha384>>(secret, input, cancel)?),
        Algorithm::Hs512 => Some(hmac::<Hmac<Sha512>>(secret, input, cancel)?),
        Algorithm::None => None,
    })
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

/// L'état de la signature d'un token en trois parties. `input` est le token sans sa signature.
pub fn assess(
    input: &str,
    signature: &str,
    announced: Announced,
    secret: &Secret,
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
    let secret = match secret.read() {
        Ok(secret) => secret,
        Err(problem) => return impossible(Obstacle::Secret(problem)),
    };
    if signature.is_empty() {
        return Ok(Signature::ToSign);
    }
    let Some(secret) = secret else {
        return Ok(Signature::NotVerified);
    };
    // Comparées telles qu'elles sont écrites : une dernière lettre changée à la main se voit
    // toujours, même quand elle ne change aucun octet. Le temps de comparaison n'apprend rien à
    // personne : le secret est déjà à l'écran.
    let expected = sign(algorithm, &secret, input, cancel)?.unwrap_or_default();
    Ok(if token::encode(&expected, cancel)? == signature {
        Signature::Valid
    } else {
        Signature::Invalid
    })
}
