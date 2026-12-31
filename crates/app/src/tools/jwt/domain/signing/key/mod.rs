//! Une clé au format PEM : la reconnaître, la lire et la résumer (RG-84 à RG-88). Sans egui (RG-19).

use base64::{Engine as _, engine::general_purpose::STANDARD};
use p256::NistP256;
use p384::NistP384;
use p521::NistP521;
use rsa::{
    BoxedUint, pkcs1,
    pkcs8::{
        AlgorithmIdentifierRef, AssociatedOid, ObjectIdentifier, PrivateKeyInfoRef,
        SubjectPublicKeyInfoRef,
        der::{Decode, asn1::AnyRef},
    },
};

use super::algorithm::Algorithm;

#[cfg(test)]
#[path = "key_test.rs"]
pub mod key_test;

/// RG-88, en bits.
const LARGEST_RSA: usize = 8192;
/// RG-87 : ce que demande la norme, en bits.
pub const RECOMMENDED_RSA: usize = 2048;

/// Le type d'une clé EC. Sa courbe est à côté.
const EC: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.10045.2.1");
const ED25519: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.3.101.112");

const BEGIN: &str = "-----BEGIN ";
const END: &str = "-----END ";
const DASHES: &str = "-----";

/// RG-80 : chaque algorithme demande un seul type de clé.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyType {
    Rsa,
    P256,
    P384,
    P521,
    Ed25519,
}

impl KeyType {
    /// Un nom technique, le même dans toutes les langues.
    pub fn name(self) -> &'static str {
        match self {
            Self::Rsa => "RSA",
            Self::P256 => "EC P-256",
            Self::P384 => "EC P-384",
            Self::P521 => "EC P-521",
            Self::Ed25519 => "Ed25519",
        }
    }
}

/// Pourquoi une clé ne peut pas servir.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyProblem {
    Unreadable,
    /// RG-85 : reconnus, mais pas pris en charge.
    Certificate,
    Jwk,
    Encrypted,
    /// RG-173 : un autre type de clé, ou une autre courbe.
    OtherType,
    /// RG-88
    TooLarge,
    WrongType {
        expected: KeyType,
        found: KeyType,
    },
    /// RG-173 : la signature de cet algorithme ne tient pas dans une clé RSA aussi courte.
    TooSmall,
}

/// RG-86 : ce qui est affiché à la place d'une clé.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeySummary {
    pub is_private: bool,
    pub key_type: KeyType,
    /// Seulement pour RSA : ailleurs, le type dit tout.
    pub bits: Option<usize>,
}

/// Ce qu'il faut dire d'une clé, sans jamais la citer (RG-15).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyNotes {
    /// Présent dès que la clé est lisible, même si elle ne convient pas à l'algorithme.
    pub summary: Option<KeySummary>,
    pub problem: Option<KeyProblem>,
}

impl KeyNotes {
    /// RG-87
    pub fn weak_size(&self) -> Option<usize> {
        self.summary?.bits.filter(|bits| *bits < RECOMMENDED_RSA)
    }

    /// RG-84 : une clé publique ne fait que vérifier.
    pub fn can_sign(&self) -> bool {
        self.problem.is_none() && self.summary.is_some_and(|summary| summary.is_private)
    }

    /// RG-96
    pub fn is_public(&self) -> bool {
        self.summary.is_some_and(|summary| !summary.is_private)
    }
}

/// Ce qui signe. Sans `Debug`, comme le secret : elle ne doit s'afficher nulle part par erreur.
pub(super) enum Signer {
    /// `Box` : bien plus grosse que les autres.
    Rsa(Box<rsa::PrivateKey>),
    P256(p256::ecdsa::SigningKey),
    P384(p384::ecdsa::SigningKey),
    P521(p521::ecdsa::SigningKey),
    Ed25519(ed25519_dalek::SigningKey),
}

/// Ce qui vérifie.
pub(super) enum Verifier {
    Rsa(rsa::PublicKey),
    P256(p256::ecdsa::VerifyingKey),
    P384(p384::ecdsa::VerifyingKey),
    P521(p521::ecdsa::VerifyingKey),
    Ed25519(ed25519_dalek::VerifyingKey),
}

/// RG-84 : une clé lue. `signer` est absent pour une clé publique.
pub struct Key {
    pub(super) signer: Option<Signer>,
    pub(super) verifier: Verifier,
    pub summary: KeySummary,
}

impl Key {
    /// RG-174 : lit la première clé prise en charge du texte, ou `None` si rien n'est saisi.
    pub fn read(text: &str) -> Result<Option<Self>, KeyProblem> {
        let mut rest = text.trim();
        if rest.is_empty() {
            return Ok(None);
        }
        if rest.starts_with('{') {
            return Err(KeyProblem::Jwk);
        }
        let mut problem = KeyProblem::Unreadable;
        while let Some((_, after)) = rest.split_once(BEGIN) {
            rest = after;
            let Some((label, after)) = after.split_once(DASHES) else {
                break;
            };
            let end = format!("{END}{label}{DASHES}");
            let body = after.split_once(&end).map(|(body, _)| body);
            match label {
                "PUBLIC KEY" => return public(body).map(Some),
                "RSA PUBLIC KEY" => return rsa_public(&decode(body)?).map(Some),
                "PRIVATE KEY" => return private(body).map(Some),
                "RSA PRIVATE KEY" => return rsa_private(&decode(body)?).map(Some),
                "EC PRIVATE KEY" => return ec_private(&decode(body)?).map(Some),
                "CERTIFICATE" | "X509 CERTIFICATE" | "TRUSTED CERTIFICATE" => {
                    problem = KeyProblem::Certificate;
                }
                "ENCRYPTED PRIVATE KEY" => problem = KeyProblem::Encrypted,
                // openssl l'écrit avant une clé EC, qui contient déjà la même information.
                "EC PARAMETERS" => {}
                _ => problem = KeyProblem::OtherType,
            }
        }
        Err(problem)
    }

    /// Cette clé convient-elle à cet algorithme ?
    pub fn check(&self, algorithm: Algorithm, expected: KeyType) -> Result<(), KeyProblem> {
        let found = self.summary.key_type;
        if found != expected {
            return Err(KeyProblem::WrongType { expected, found });
        }
        let minimum = algorithm.minimum_rsa();
        if self.summary.bits.is_some_and(|bits| bits < minimum) {
            return Err(KeyProblem::TooSmall);
        }
        Ok(())
    }

    fn new(signer: Option<Signer>, verifier: Verifier) -> Self {
        let (key_type, bits) = match &verifier {
            Verifier::Rsa(key) => (KeyType::Rsa, Some(rsa_bits(key))),
            Verifier::P256(_) => (KeyType::P256, None),
            Verifier::P384(_) => (KeyType::P384, None),
            Verifier::P521(_) => (KeyType::P521, None),
            Verifier::Ed25519(_) => (KeyType::Ed25519, None),
        };
        Self {
            summary: KeySummary {
                is_private: signer.is_some(),
                key_type,
                bits,
            },
            signer,
            verifier,
        }
    }
}

/// Une clé qui permet de signer permet aussi de vérifier.
impl From<Signer> for Key {
    fn from(signer: Signer) -> Self {
        let verifier = match &signer {
            Signer::Rsa(key) => Verifier::Rsa(key.to_public_key()),
            Signer::P256(key) => Verifier::P256(*key.verifying_key()),
            Signer::P384(key) => Verifier::P384(*key.verifying_key()),
            Signer::P521(key) => Verifier::P521(*key.verifying_key()),
            Signer::Ed25519(key) => Verifier::Ed25519(key.verifying_key()),
        };
        Self::new(Some(signer), verifier)
    }
}

impl From<Verifier> for Key {
    fn from(verifier: Verifier) -> Self {
        Self::new(None, verifier)
    }
}

/// Une erreur d'une bibliothèque, sans détail utile à l'écran.
fn unreadable<E>(_: E) -> KeyProblem {
    KeyProblem::Unreadable
}

/// Les octets entre BEGIN et END. `body` est absent si la ligne END manque.
fn decode(body: Option<&str>) -> Result<Vec<u8>, KeyProblem> {
    let body = body.ok_or(KeyProblem::Unreadable)?;
    // RG-85 : l'ancienne façon de protéger une clé, « Proc-Type: 4,ENCRYPTED ».
    if body.contains("ENCRYPTED") {
        return Err(KeyProblem::Encrypted);
    }
    // Un collage peut ajouter des espaces ou couper les lignes autrement.
    let body: String = body.split_whitespace().collect();
    STANDARD.decode(body).map_err(unreadable)
}

/// Le type annoncé par une clé `PUBLIC KEY` ou `PRIVATE KEY`.
fn key_type(algorithm: &AlgorithmIdentifierRef<'_>) -> Result<KeyType, KeyProblem> {
    let is_curve = |curve| algorithm.parameters_oid().is_ok_and(|found| found == curve);
    match algorithm.oid {
        pkcs1::ALGORITHM_OID => Ok(KeyType::Rsa),
        ED25519 => Ok(KeyType::Ed25519),
        EC if is_curve(NistP256::OID) => Ok(KeyType::P256),
        EC if is_curve(NistP384::OID) => Ok(KeyType::P384),
        EC if is_curve(NistP521::OID) => Ok(KeyType::P521),
        _ => Err(KeyProblem::OtherType),
    }
}

fn public(body: Option<&str>) -> Result<Key, KeyProblem> {
    let bytes = decode(body)?;
    let info = SubjectPublicKeyInfoRef::from_der(&bytes).map_err(unreadable)?;
    let verifier = match key_type(&info.algorithm)? {
        KeyType::Rsa => {
            let bytes = info.subject_public_key.as_bytes();
            return rsa_public(bytes.ok_or(KeyProblem::Unreadable)?);
        }
        KeyType::P256 => Verifier::P256(info.try_into().map_err(unreadable)?),
        KeyType::P384 => Verifier::P384(info.try_into().map_err(unreadable)?),
        KeyType::P521 => Verifier::P521(info.try_into().map_err(unreadable)?),
        KeyType::Ed25519 => Verifier::Ed25519(info.try_into().map_err(unreadable)?),
    };
    Ok(verifier.into())
}

fn private(body: Option<&str>) -> Result<Key, KeyProblem> {
    let bytes = decode(body)?;
    let info = PrivateKeyInfoRef::from_der(&bytes).map_err(unreadable)?;
    let signer = match key_type(&info.algorithm)? {
        KeyType::Rsa => return rsa_private(info.private_key.as_bytes()),
        KeyType::P256 => Signer::P256(info.try_into().map_err(unreadable)?),
        KeyType::P384 => Signer::P384(info.try_into().map_err(unreadable)?),
        KeyType::P521 => Signer::P521(info.try_into().map_err(unreadable)?),
        KeyType::Ed25519 => Signer::Ed25519(info.try_into().map_err(unreadable)?),
    };
    Ok(signer.into())
}

/// Une clé `EC PRIVATE KEY`. Une seule courbe l'accepte : la sienne.
fn ec_private(bytes: &[u8]) -> Result<Key, KeyProblem> {
    if let Ok(key) = p256::SecretKey::from_sec1_der(bytes) {
        return Ok(Signer::P256(key.into()).into());
    }
    if let Ok(key) = p384::SecretKey::from_sec1_der(bytes) {
        return Ok(Signer::P384(key.into()).into());
    }
    if let Ok(key) = p521::SecretKey::from_sec1_der(bytes) {
        return Ok(Signer::P521(key.into()).into());
    }
    // Bien formée, elle est donc sur une autre courbe.
    Err(match AnyRef::from_der(bytes) {
        Ok(_) => KeyProblem::OtherType,
        Err(_) => KeyProblem::Unreadable,
    })
}

fn rsa_public(bytes: &[u8]) -> Result<Key, KeyProblem> {
    let parts = pkcs1::RsaPublicKeyRef::from_der(bytes).map_err(unreadable)?;
    let modulus = number(parts.modulus.as_bytes())?;
    let exponent = number(parts.public_exponent.as_bytes())?;
    // RG-87 : une clé courte est acceptée, avec un avertissement.
    let key = rsa::PublicKey::new_with_size_limits(modulus, exponent, 1..=LARGEST_RSA);
    Ok(Verifier::Rsa(key.map_err(unreadable)?).into())
}

fn rsa_private(bytes: &[u8]) -> Result<Key, KeyProblem> {
    let parts = pkcs1::RsaPrivateKeyRef::from_der(bytes).map_err(unreadable)?;
    // RG-88 : avant tout calcul, que la bibliothèque ferait quelle que soit la taille.
    number(parts.modulus.as_bytes())?;
    let key = rsa::PrivateKey::try_from(parts).map_err(unreadable)?;
    Ok(Signer::Rsa(Box::new(key)).into())
}

/// Un nombre d'une clé RSA. RG-88 : aucun n'a le droit de dépasser la limite.
fn number(bytes: &[u8]) -> Result<BoxedUint, KeyProblem> {
    let zeros = bytes
        .first()
        .map_or(0, |byte| byte.leading_zeros() as usize);
    let bits = bytes.len() * 8 - zeros;
    if bits > LARGEST_RSA {
        return Err(KeyProblem::TooLarge);
    }
    let precision = u32::try_from(bytes.len() * 8).map_err(unreadable)?;
    BoxedUint::from_be_slice(bytes, precision).map_err(unreadable)
}

fn rsa_bits(key: &rsa::PublicKey) -> usize {
    use rsa::traits::PublicKeyParts as _;
    key.n().bit_width() as usize
}
