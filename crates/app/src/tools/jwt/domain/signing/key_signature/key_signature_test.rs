use super::*;
use crate::tools::jwt::domain::{
    signing::{
        algorithm::{Named, Needs, announced},
        key::{KeyProblem, KeyType, key_test as keys},
    },
    token,
};

/// Un token de chaque algorithme, signé par Node.
const NODE_TOKENS: &str = include_str!("../../../test_keys/tokens-node.txt");
/// RFC 7515, annexes A.2 à A.4. RFC 7520, 4.2. RFC 8037, annexe A.4.
const RFC_TOKENS: &str = include_str!("../../../test_keys/tokens-rfc.txt");

/// Ce qui est signé, la signature et l'algorithme annoncé.
fn open(token: &str) -> (&str, Vec<u8>, Algorithm) {
    let cancel = Cancel::default();
    let (input, signature) = token.rsplit_once('.').expect("three parts");
    let decode = |part| {
        let bytes = token::decode(part, &cancel).expect("not cancelled");
        bytes.expect("base64")
    };
    let header = decode(input.split('.').next().expect("a header"));
    let header = String::from_utf8(header).expect("text");
    let Named::Known(algorithm) = announced(&header, &cancel)
        .expect("not cancelled")
        .algorithm
    else {
        panic!("unknown algorithm");
    };
    (input, decode(signature), algorithm)
}

/// La clé privée puis la clé publique des tokens de test.
fn pair(algorithm: Algorithm) -> [&'static str; 2] {
    match algorithm {
        Algorithm::Es256 => [keys::P256, keys::P256_PUBLIC],
        Algorithm::Es384 => [keys::P384, keys::P384_PUBLIC],
        Algorithm::Es512 => [keys::P521, keys::P521_PUBLIC],
        Algorithm::EdDsa => [keys::ED25519, keys::ED25519_PUBLIC],
        _ => [keys::RSA, keys::RSA_PUBLIC],
    }
}

fn verifies(key: &str, algorithm: Algorithm, input: &str, signature: &[u8]) -> bool {
    let key = keys::read(key);
    let verified = key.verifies(algorithm, input, signature, &Cancel::default());
    verified.expect("not cancelled")
}

// RG-76, RG-79, RG-80 : valides avec la clé publique et la clé privée, invalides avec un octet changé.
#[test]
fn tokens_signed_elsewhere_are_verified() {
    let mut seen = Vec::new();
    for token in NODE_TOKENS.lines().chain(RFC_TOKENS.lines()) {
        let (input, signature, algorithm) = open(token);
        seen.push(algorithm);
        // La RFC 7520 a sa propre clé, et son en-tête la nomme.
        let candidates = if input.starts_with("eyJhbGciOiJQUzM4NCIsImtpZCI") {
            [keys::RSA_RFC7520_PUBLIC; 2]
        } else {
            pair(algorithm)
        };
        for key in candidates {
            assert!(verifies(key, algorithm, input, &signature), "{token}");
            assert!(!verifies(key, algorithm, &format!("{input}A"), &signature));
        }
        for at in [0, signature.len() / 2, signature.len() - 1] {
            let mut damaged = signature.clone();
            damaged[at] ^= 1;
            assert!(!verifies(candidates[1], algorithm, input, &damaged));
        }
        // Trop courte, trop longue ou vide : jamais de plantage.
        let longer = [&signature[..], &[0]].concat();
        for wrong in [&signature[1..], &longer, &[]] {
            assert!(!verifies(candidates[1], algorithm, input, wrong));
        }
    }
    for algorithm in Algorithm::ALL {
        let has_key = matches!(algorithm.needs(), Needs::Key(_));
        assert_eq!(seen.contains(&algorithm), has_key, "{algorithm:?}");
    }
}

// RG-80 : ce que l'outil signe est valide. `RS…` et `EdDSA` donnent exactement la signature attendue.
#[test]
fn every_algorithm_verifies_its_own_signature() {
    let cancel = Cancel::default();
    for token in NODE_TOKENS.lines() {
        let (input, expected, algorithm) = open(token);
        let [private, public] = pair(algorithm);
        let sign = |key| {
            let signature = keys::read(key).sign(algorithm, input, &cancel);
            signature.expect("not cancelled")
        };
        let signature = sign(private).expect("a signature");
        assert!(verifies(public, algorithm, input, &signature));
        let is_fixed = matches!(
            algorithm,
            Algorithm::Rs256 | Algorithm::Rs384 | Algorithm::Rs512 | Algorithm::EdDsa
        );
        if is_fixed {
            assert_eq!(signature, expected, "{algorithm:?}");
        }
        // RG-96
        assert_eq!(sign(public), None);
    }
}

// RG-87, RG-173 : une clé de 1024 bits signe quand même. Seul `PS512` n'y tient pas.
#[test]
fn a_short_key_signs_when_there_is_room() {
    let key = keys::read(keys::RSA_1024);
    for algorithm in Algorithm::ALL {
        let Needs::Key(KeyType::Rsa) = algorithm.needs() else {
            continue;
        };
        let signature = key.sign(algorithm, "a.b", &Cancel::default());
        let signature = signature.expect("not cancelled");
        let expected = signature.is_none().then_some(KeyProblem::TooSmall);
        assert_eq!(key.check(algorithm, KeyType::Rsa).err(), expected);
        assert_eq!(expected.is_some(), algorithm == Algorithm::Ps512);
    }
}

// RG-145
#[test]
fn a_cancelled_signature_stops() {
    let cancel = crate::core::worker::cancelled();
    for token in NODE_TOKENS.lines() {
        let (input, signature, algorithm) = open(token);
        let key = keys::read(pair(algorithm)[0]);
        assert_eq!(key.sign(algorithm, input, &cancel), Err(Cancelled));
        let verified = key.verifies(algorithm, input, &signature, &cancel);
        assert_eq!(verified, Err(Cancelled));
    }
}
