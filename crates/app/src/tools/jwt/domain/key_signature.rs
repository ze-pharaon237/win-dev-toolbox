//! Signer et vérifier avec une clé : `RS…`, `PS…`, `ES…` et `EdDSA` (F-24, RG-80). Sans egui (RG-19).

use ed25519_dalek::Signer as _;
use p256::ecdsa::signature::hazmat::{PrehashSigner, PrehashVerifier};
use rsa::pkcs8::AssociatedOid;
use sha2::{Digest, Sha256, Sha384, Sha512, digest::FixedOutputReset};

use super::{
    algorithm::{Algorithm, Hash, Padding},
    key::{Key, Signer, Verifier},
};
use crate::core::worker::{Cancel, Cancelled};

#[cfg(test)]
#[path = "key_signature_test.rs"]
mod key_signature_test;

/// Entre deux contrôles d'annulation (RG-145).
const CHUNK: usize = 64 * 1024;

impl Key {
    /// La signature d'un texte, ou `None` avec une clé publique (RG-96). La clé a déjà été contrôlée
    /// avec `check`.
    pub fn sign(
        &self,
        algorithm: Algorithm,
        input: &str,
        cancel: &Cancel,
    ) -> Result<Option<Vec<u8>>, Cancelled> {
        let input = input.as_bytes();
        let Some(signer) = &self.signer else {
            return Ok(None);
        };
        Ok(match signer {
            Signer::Rsa(key) => {
                let Some((padding, hash)) = algorithm.rsa_scheme() else {
                    return Ok(None);
                };
                let sign = match hash {
                    Hash::Sha256 => sign_rsa::<Sha256>,
                    Hash::Sha384 => sign_rsa::<Sha384>,
                    Hash::Sha512 => sign_rsa::<Sha512>,
                };
                sign(key, padding, input, cancel)?
            }
            Signer::P256(key) => {
                let hash = hash::<Sha256>(input, cancel)?;
                let signature: Result<p256::ecdsa::Signature, _> = key.sign_prehash(&hash);
                signature
                    .ok()
                    .map(|signature| signature.to_bytes().to_vec())
            }
            Signer::P384(key) => {
                let hash = hash::<Sha384>(input, cancel)?;
                let signature: Result<p384::ecdsa::Signature, _> = key.sign_prehash(&hash);
                signature
                    .ok()
                    .map(|signature| signature.to_bytes().to_vec())
            }
            Signer::P521(key) => {
                let hash = hash::<Sha512>(input, cancel)?;
                let signature: Result<p521::ecdsa::Signature, _> = key.sign_prehash(&hash);
                signature
                    .ok()
                    .map(|signature| signature.to_bytes().to_vec())
            }
            Signer::Ed25519(key) => {
                cancel.check()?;
                Some(key.sign(input).to_vec())
            }
        })
    }

    /// Cette signature est-elle celle de ce texte ?
    pub fn verifies(
        &self,
        algorithm: Algorithm,
        input: &str,
        signature: &[u8],
        cancel: &Cancel,
    ) -> Result<bool, Cancelled> {
        let input = input.as_bytes();
        Ok(match &self.verifier {
            Verifier::Rsa(key) => {
                let Some((padding, hash)) = algorithm.rsa_scheme() else {
                    return Ok(false);
                };
                let verify = match hash {
                    Hash::Sha256 => verify_rsa::<Sha256>,
                    Hash::Sha384 => verify_rsa::<Sha384>,
                    Hash::Sha512 => verify_rsa::<Sha512>,
                };
                verify(key, padding, input, signature, cancel)?
            }
            Verifier::P256(key) => {
                let hash = hash::<Sha256>(input, cancel)?;
                p256::ecdsa::Signature::from_slice(signature)
                    .is_ok_and(|signature| key.verify_prehash(&hash, &signature).is_ok())
            }
            Verifier::P384(key) => {
                let hash = hash::<Sha384>(input, cancel)?;
                p384::ecdsa::Signature::from_slice(signature)
                    .is_ok_and(|signature| key.verify_prehash(&hash, &signature).is_ok())
            }
            Verifier::P521(key) => {
                let hash = hash::<Sha512>(input, cancel)?;
                p521::ecdsa::Signature::from_slice(signature)
                    .is_ok_and(|signature| key.verify_prehash(&hash, &signature).is_ok())
            }
            Verifier::Ed25519(key) => {
                cancel.check()?;
                ed25519_dalek::Signature::from_slice(signature)
                    .is_ok_and(|signature| key.verify_strict(input, &signature).is_ok())
            }
        })
    }
}

/// Le condensat d'un texte, calculé par morceaux pour pouvoir s'arrêter.
fn hash<D: Digest>(input: &[u8], cancel: &Cancel) -> Result<Vec<u8>, Cancelled> {
    let mut digest = D::new();
    for chunk in input.chunks(CHUNK) {
        cancel.check()?;
        digest.update(chunk);
    }
    Ok(digest.finalize().to_vec())
}

fn sign_rsa<D: Digest + AssociatedOid + FixedOutputReset>(
    key: &rsa::PrivateKey,
    padding: Padding,
    input: &[u8],
    cancel: &Cancel,
) -> Result<Option<Vec<u8>>, Cancelled> {
    let hash = hash::<D>(input, cancel)?;
    let signature = match padding {
        Padding::Pkcs1 => key.pkcs1v15_sign_prehash::<D>(&hash),
        Padding::Pss => key.pss_sign_prehash::<D>(&hash),
    };
    Ok(signature.ok())
}

fn verify_rsa<D: Digest + AssociatedOid + FixedOutputReset>(
    key: &rsa::PublicKey,
    padding: Padding,
    input: &[u8],
    signature: &[u8],
    cancel: &Cancel,
) -> Result<bool, Cancelled> {
    let hash = hash::<D>(input, cancel)?;
    let verified = match padding {
        Padding::Pkcs1 => key.pkcs1v15_verify_prehash::<D>(&hash, signature),
        Padding::Pss => key.pss_verify_prehash::<D>(&hash, signature),
    };
    Ok(verified.is_ok())
}
