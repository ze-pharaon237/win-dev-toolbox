//! Toutes ces clés sont fausses ou publiées dans une RFC : elles ne protègent rien.
//! `rsa-2048`, `p256` et `p521` viennent de la RFC 7515, `ed25519` de la RFC 8037 et `rfc7520` de la
//! RFC 7520. Les autres, et les tokens de `tokens-node.txt`, ont été faits avec Node.

use rsa::pkcs1::der::{Encode, asn1::UintRef};

use super::{super::algorithm::Needs, *};

macro_rules! test_key {
    ($file:literal) => {
        include_str!(concat!("../../../test_keys/", $file))
    };
}

pub const RSA: &str = test_key!("rsa-2048.pkcs8.pem");
pub const RSA_PUBLIC: &str = test_key!("rsa-2048.public.pem");
pub const RSA_PKCS1: &str = test_key!("rsa-2048.pkcs1.pem");
pub const RSA_PKCS1_PUBLIC: &str = test_key!("rsa-2048.pkcs1-public.pem");
pub const RSA_1024: &str = test_key!("rsa-1024.pkcs8.pem");
pub const RSA_1024_PUBLIC: &str = test_key!("rsa-1024.public.pem");
pub const RSA_RFC7520_PUBLIC: &str = test_key!("rfc7520.public.pem");
pub const P256: &str = test_key!("p256.pkcs8.pem");
pub const P256_SEC1: &str = test_key!("p256.sec1.pem");
pub const P256_PUBLIC: &str = test_key!("p256.public.pem");
pub const P384: &str = test_key!("p384.pkcs8.pem");
pub const P384_SEC1: &str = test_key!("p384.sec1.pem");
pub const P384_PUBLIC: &str = test_key!("p384.public.pem");
pub const P521: &str = test_key!("p521.pkcs8.pem");
pub const P521_SEC1: &str = test_key!("p521.sec1.pem");
pub const P521_PUBLIC: &str = test_key!("p521.public.pem");
pub const ED25519: &str = test_key!("ed25519.pkcs8.pem");
pub const ED25519_PUBLIC: &str = test_key!("ed25519.public.pem");
const SECP256K1_PUBLIC: &str = test_key!("secp256k1.public.pem");

pub fn read(text: &str) -> Key {
    let key = Key::read(text).unwrap_or_else(|problem| panic!("{problem:?}"));
    key.expect("a key")
}

fn problem(text: &str) -> Option<KeyProblem> {
    Key::read(text).err()
}

fn pem(label: &str, bytes: &[u8]) -> String {
    let body = STANDARD.encode(bytes);
    format!("-----BEGIN {label}-----\n{body}\n-----END {label}-----\n")
}

/// Un nombre impair d'exactement `bits` bits.
fn odd(bits: usize) -> Vec<u8> {
    let mut bytes = vec![0; bits.div_ceil(8)];
    bytes[0] = 1 << ((bits - 1) % 8);
    *bytes.last_mut().expect("not empty") |= 1;
    bytes
}

fn uint(bytes: &[u8]) -> UintRef<'_> {
    UintRef::new(bytes).expect("a number")
}

/// Une fausse clé RSA publique de cette taille.
fn rsa_public_of(bits: usize) -> String {
    let modulus = odd(bits);
    let key = pkcs1::RsaPublicKeyRef {
        modulus: uint(&modulus),
        public_exponent: uint(&[1, 0, 1]),
    };
    pem("RSA PUBLIC KEY", &key.to_der().expect("DER"))
}

// RG-84, RG-86 : les cinq formats, et le résumé de chaque clé.
#[test]
fn every_pem_format_is_read() {
    let rsa = (KeyType::Rsa, Some(2048));
    let small = (KeyType::Rsa, Some(1024));
    for (text, is_private, (key_type, bits)) in [
        (RSA, true, rsa),
        (RSA_PKCS1, true, rsa),
        (RSA_PUBLIC, false, rsa),
        (RSA_PKCS1_PUBLIC, false, rsa),
        (RSA_RFC7520_PUBLIC, false, rsa),
        (RSA_1024, true, small),
        (RSA_1024_PUBLIC, false, small),
        (P256, true, (KeyType::P256, None)),
        (P256_SEC1, true, (KeyType::P256, None)),
        (P256_PUBLIC, false, (KeyType::P256, None)),
        (P384, true, (KeyType::P384, None)),
        (P384_SEC1, true, (KeyType::P384, None)),
        (P384_PUBLIC, false, (KeyType::P384, None)),
        (P521, true, (KeyType::P521, None)),
        (P521_SEC1, true, (KeyType::P521, None)),
        (P521_PUBLIC, false, (KeyType::P521, None)),
        (ED25519, true, (KeyType::Ed25519, None)),
        (ED25519_PUBLIC, false, (KeyType::Ed25519, None)),
    ] {
        let expected = KeySummary {
            is_private,
            key_type,
            bits,
        };
        assert_eq!(read(text).summary, expected, "{text}");
    }
    assert!(Key::read(" \r\n ").is_ok_and(|key| key.is_none()));
}

// RG-84, RG-174 : un collage peut changer les espaces, et openssl écrit deux blocs pour une clé EC.
#[test]
fn a_pasted_key_is_read_despite_its_layout() {
    let windows = RSA.replace('\n', "\r\n");
    let indented = RSA.replace('\n', "\n    ");
    let one_line = RSA.replace('\n', " ");
    for text in [&windows, &indented, &one_line] {
        assert_eq!(read(text).summary, read(RSA).summary);
    }
    let parameters = pem("EC PARAMETERS", &[6, 8, 42, 134, 72, 206, 61, 3, 1, 7]);
    let certificate = pem("CERTIFICATE", b"faux");
    for before in [parameters, certificate, "Une note.\n".to_owned()] {
        let text = format!("{before}{P256_SEC1}");
        assert_eq!(read(&text).summary.key_type, KeyType::P256);
    }
}

// RG-85 : reconnus, avec leur propre message. Une clé abîmée est « illisible ».
#[test]
fn other_formats_are_recognized() {
    let old_encrypted = RSA_PKCS1.replace(
        "KEY-----\nMII",
        "KEY-----\nProc-Type: 4,ENCRYPTED\nDEK-Info: AES-256-CBC,00\n\nMII",
    );
    assert_ne!(old_encrypted, RSA_PKCS1);
    let cut = &RSA[..RSA.len() / 2];
    let damaged = RSA.replace("\nMII", "\nMIJ");
    let not_base64 = P256.replace("\nM", "\né");
    for (text, expected) in [
        (
            pem("CERTIFICATE", b"faux").as_str(),
            KeyProblem::Certificate,
        ),
        ("-----BEGIN CERTIFICATE-----\nZmF1", KeyProblem::Certificate),
        (r#" {"kty":"RSA","n":"faux"}"#, KeyProblem::Jwk),
        (r#"{"keys":[]}"#, KeyProblem::Jwk),
        (
            pem("ENCRYPTED PRIVATE KEY", b"faux").as_str(),
            KeyProblem::Encrypted,
        ),
        (&old_encrypted, KeyProblem::Encrypted),
        (SECP256K1_PUBLIC, KeyProblem::OtherType),
        (
            pem("OPENSSH PRIVATE KEY", b"faux").as_str(),
            KeyProblem::OtherType,
        ),
        ("un secret", KeyProblem::Unreadable),
        ("-----BEGIN ", KeyProblem::Unreadable),
        (cut, KeyProblem::Unreadable),
        (&damaged, KeyProblem::Unreadable),
        (&not_base64, KeyProblem::Unreadable),
        (pem("PUBLIC KEY", b"faux").as_str(), KeyProblem::Unreadable),
        (
            pem("EC PRIVATE KEY", b"faux").as_str(),
            KeyProblem::Unreadable,
        ),
    ] {
        assert_eq!(problem(text), Some(expected), "{text}");
    }
}

// RG-87 : 2048 bits suffisent, 2047 sont signalés sans être refusés.
#[test]
fn a_short_rsa_key_is_reported() {
    let weak = |bits| {
        let summary = Some(read(&rsa_public_of(bits)).summary);
        let notes = KeyNotes {
            summary,
            problem: None,
        };
        notes.weak_size()
    };
    assert_eq!(weak(2048), None);
    assert_eq!(weak(2047), Some(2047));
    assert_eq!(weak(512), Some(512));
}

// RG-88 : 8192 bits sont acceptés, un de plus est refusé, avant tout calcul pour une clé privée.
#[test]
fn a_huge_rsa_key_is_refused() {
    assert_eq!(read(&rsa_public_of(8192)).summary.bits, Some(8192));
    assert_eq!(problem(&rsa_public_of(8193)), Some(KeyProblem::TooLarge));
    let private_of = |bits| {
        let modulus = odd(bits);
        let one = uint(&[1]);
        let key = pkcs1::RsaPrivateKeyRef {
            modulus: uint(&modulus),
            public_exponent: uint(&[1, 0, 1]),
            private_exponent: one,
            prime1: one,
            prime2: one,
            exponent1: one,
            exponent2: one,
            coefficient: one,
            other_prime_infos: None,
        };
        pem("RSA PRIVATE KEY", &key.to_der().expect("DER"))
    };
    assert_eq!(problem(&private_of(8193)), Some(KeyProblem::TooLarge));
    // Assez petite, mais fausse.
    assert_eq!(problem(&private_of(8192)), Some(KeyProblem::Unreadable));
}

// RG-80 : chaque algorithme refuse les clés des autres.
#[test]
fn each_algorithm_wants_its_type_of_key() {
    let keys = [RSA, P256, P384, P521, ED25519].map(read);
    for algorithm in Algorithm::ALL {
        let Needs::Key(expected) = algorithm.needs() else {
            continue;
        };
        for key in &keys {
            let found = key.summary.key_type;
            let problem = (found != expected).then_some(KeyProblem::WrongType { expected, found });
            assert_eq!(key.check(algorithm, expected).err(), problem);
        }
    }
}
