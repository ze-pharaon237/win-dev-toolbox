use super::*;
use crate::tools::jwt::domain::{
    signing::{
        algorithm::announced,
        credentials::Credential,
        secret::{Encoding, Secret},
    },
    token::{self, token_test::fake},
};

/// RFC 7515, annexe A.1.
const RFC_TOKEN: &str = "eyJ0eXAiOiJKV1QiLA0KICJhbGciOiJIUzI1NiJ9.eyJpc3MiOiJqb2UiLA0KICJleHAiOjEzMDA4MTkzODAsDQogImh0dHA6Ly9leGFtcGxlLmNvbS9pc19yb290Ijp0cnVlfQ.dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
const RFC_SECRET: &str =
    "AyM1SysPpbyDfgZld3umj1qzKObwVMkoqQ-EstJQLr_T-1qS0gZH75aKtMN3Yj0iPS4hcgUuTwjAzZr1Z9CAow";

fn text(secret: &str) -> Secret {
    Secret {
        text: secret.to_owned(),
        encoding: Encoding::Text,
        ..Secret::default()
    }
}

fn state(token: &str, secret: &Secret, origin: Origin) -> Signature {
    let cancel = Cancel::default();
    let (input, signature) = token.rsplit_once('.').expect("three parts");
    let header = input.split('.').next().expect("a header");
    let header = token::decode(header, &cancel).expect("not cancelled");
    let header = String::from_utf8(header.expect("base64")).expect("text");
    let announced = announced(&header, &cancel).expect("not cancelled");
    let credentials = Credentials::from(secret.clone());
    assess(input, signature, announced, &credentials, origin, &cancel).expect("not cancelled")
}

fn sign(
    algorithm: Algorithm,
    secret: &[u8],
    input: &str,
    cancel: &Cancel,
) -> Result<Option<Vec<u8>>, Cancelled> {
    Credential::Secret(secret.to_vec()).sign(algorithm, input, cancel)
}

fn signed(header: &str, algorithm: Algorithm, secret: &[u8]) -> String {
    let cancel = Cancel::default();
    let token = fake(header, "{}");
    let (input, _) = token.rsplit_once('.').expect("three parts");
    let bytes = sign(algorithm, secret, input, &cancel).expect("not cancelled");
    let signature = token::encode(&bytes.unwrap_or_default(), &cancel).expect("not cancelled");
    format!("{input}.{signature}")
}

fn hexadecimal(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

// RG-80 : les exemples officiels de HMAC (RFC 4231, cas 2).
#[test]
fn signatures_match_the_official_examples() {
    let input = "what do ya want for nothing?";
    for (algorithm, expected) in [
        (
            Algorithm::Hs256,
            "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843",
        ),
        (
            Algorithm::Hs384,
            "af45d2e376484031617f78d2b58a6b1b9c7ef464f5a01b47e42ec3736322445e8e2240ca5e69e2c78b3239ecfab21649",
        ),
        (
            Algorithm::Hs512,
            "164b7a7bfcf819e2e395fbe73b56e0a387bd64222e831fd610270cd7ea2505549758bf75c05a994a6d034f65f8f0e6fdcaeab1a34d4a6b4b636e070a38bce737",
        ),
    ] {
        let bytes = sign(algorithm, b"Jefe", input, &Cancel::default()).expect("not cancelled");
        assert_eq!(hexadecimal(&bytes.expect("a signature")), expected);
    }
}

// RG-76 : l'exemple de la RFC 7515 est valide. Chaque lettre changée le rend invalide.
#[test]
fn the_rfc_token_is_valid_until_a_letter_changes() {
    let secret = Secret {
        text: RFC_SECRET.to_owned(),
        encoding: Encoding::Base64,
        ..Secret::default()
    };
    assert_eq!(state(RFC_TOKEN, &secret, Origin::Mine), Signature::Valid);
    let start = RFC_TOKEN.rfind('.').expect("a signature") + 1;
    for at in start..RFC_TOKEN.len() {
        let mut damaged = RFC_TOKEN.to_owned();
        let other = if damaged[at..].starts_with('k') {
            "l"
        } else {
            "k"
        };
        damaged.replace_range(at..=at, other);
        let state = state(&damaged, &secret, Origin::Mine);
        assert_eq!(state, Signature::Invalid, "{at}");
    }
    let wrong = state(RFC_TOKEN, &text("autre"), Origin::Mine);
    assert_eq!(wrong, Signature::Invalid);
    let missing = state(RFC_TOKEN, &Secret::default(), Origin::Mine);
    assert_eq!(missing, Signature::NotVerified);
}

// RG-79, RG-80 : chaque algorithme relit sa propre signature, et pas celle d'un autre secret.
#[test]
fn every_algorithm_verifies_its_own_signature() {
    for algorithm in [Algorithm::Hs256, Algorithm::Hs384, Algorithm::Hs512] {
        let header = format!("{{\"alg\":\"{}\"}}", algorithm.name());
        let token = signed(&header, algorithm, b"secret");
        let valid = state(&token, &text("secret"), Origin::Mine);
        assert_eq!(valid, Signature::Valid);
        let invalid = state(&token, &text("Secret"), Origin::Mine);
        assert_eq!(invalid, Signature::Invalid);
    }
}

// RG-77, RG-91 : jamais « valide », même avec une clé.
#[test]
fn an_unsigned_token_is_never_valid() {
    let secret = text("secret");
    for name in ["none", "None", "NONE"] {
        let header = format!("{{\"alg\":\"{name}\"}}");
        for token in [
            signed(&header, Algorithm::None, b""),
            signed(&header, Algorithm::Hs256, b"secret"),
        ] {
            assert_eq!(state(&token, &secret, Origin::Mine), Signature::Unsigned);
        }
    }
    let emptied = signed("{\"alg\":\"HS256\"}", Algorithm::None, b"");
    assert_eq!(state(&emptied, &secret, Origin::Mine), Signature::Unsigned);
}

// RG-81 : un token signé avec le texte d'une clé publique n'est jamais « valide ».
#[test]
fn a_public_key_never_verifies_an_hmac() {
    let key = "-----BEGIN PUBLIC KEY-----\nZmF1c3Nl\n-----END PUBLIC KEY-----";
    let token = signed("{\"alg\":\"HS256\"}", Algorithm::Hs256, key.as_bytes());
    let expected = Signature::Impossible(Obstacle::Secret(SecretProblem::IsKey));
    assert_eq!(state(&token, &text(key), Origin::Mine), expected);
}

// RG-82, et « Erreurs et limites » : la raison est donnée, avec ou sans clé.
#[test]
fn what_cannot_be_verified_says_why() {
    let critical = "{\"alg\":\"HS256\",\"crit\":[\"b64\"]}";
    for (header, obstacle) in [
        (critical, Obstacle::Critical),
        ("{\"alg\":\"ES256K\"}", Obstacle::UnsupportedAlgorithm),
        ("{}", Obstacle::MissingAlgorithm),
    ] {
        let token = signed(header, Algorithm::Hs256, b"secret");
        for secret in [text("secret"), Secret::default()] {
            let state = state(&token, &secret, Origin::Mine);
            assert_eq!(state, Signature::Impossible(obstacle), "{header}");
        }
    }
    let token = signed("{\"alg\":\"HS256\"}", Algorithm::Hs256, b"secret");
    let not_base64 = Secret {
        text: "é".to_owned(),
        encoding: Encoding::Base64,
        ..Secret::default()
    };
    let expected = Signature::Impossible(Obstacle::Secret(SecretProblem::NotBase64));
    assert_eq!(state(&token, &not_base64, Origin::Mine), expected);
}

// RG-145
#[test]
fn a_cancelled_signature_stops() {
    let cancel = crate::core::worker::cancelled();
    let result = sign(Algorithm::Hs256, b"secret", "a.b", &cancel);
    assert_eq!(result, Err(Cancelled));
}
