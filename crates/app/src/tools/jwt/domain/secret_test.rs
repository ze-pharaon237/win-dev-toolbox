use base64::engine::general_purpose::STANDARD;

use super::*;

/// Une fausse clé : seule sa première ligne compte.
const PUBLIC_KEY: &str = "-----BEGIN PUBLIC KEY-----\nZmF1c3Nl\n-----END PUBLIC KEY-----\n";

fn secret(text: &str, encoding: Encoding) -> Secret {
    Secret {
        text: text.to_owned(),
        encoding,
        ..Secret::default()
    }
}

fn bytes(text: &str, encoding: Encoding) -> Option<Vec<u8>> {
    secret(text, encoding).read().expect("a usable secret")
}

// RG-83 : les retours à la ligne aux deux bouts sont retirés, pas les espaces ni ceux du milieu.
#[test]
fn a_text_secret_keeps_its_spaces() {
    let read = |text| bytes(text, Encoding::Text);
    assert_eq!(read("\r\nsecret\r\n").as_deref(), Some(&b"secret"[..]));
    assert_eq!(read(" a\nb \n").as_deref(), Some(&b" a\nb "[..]));
    assert_eq!(read("é").as_deref(), Some("é".as_bytes()));
    assert_eq!(read(""), None);
    assert_eq!(read("\n\n"), None);
}

// RG-83 : les deux alphabets, avec ou sans « = », et les espaces ne comptent pas.
#[test]
fn a_base64_secret_is_decoded() {
    for text in ["+/8=", "-_8=", "-_8", " -_\n8= \n"] {
        let read = bytes(text, Encoding::Base64);
        assert_eq!(read.as_deref(), Some(&[0xfb, 0xff][..]), "{text}");
    }
    assert_eq!(bytes("", Encoding::Base64), None);
    for wrong in ["é", "a", "mot de passe !"] {
        let read = secret(wrong, Encoding::Base64).read();
        assert_eq!(read, Err(SecretProblem::NotBase64), "{wrong}");
    }
}

// RG-81 : une clé n'est jamais acceptée comme secret, même encodée une fois de plus.
#[test]
fn a_key_is_not_a_secret() {
    let is_key = Err(SecretProblem::IsKey);
    for encoding in [Encoding::Text, Encoding::Base64] {
        assert_eq!(secret(PUBLIC_KEY, encoding).read(), is_key);
        let private = PUBLIC_KEY.replace("PUBLIC", "RSA PRIVATE");
        assert_eq!(secret(&private, encoding).read(), is_key);
    }
    let encoded = STANDARD.encode(PUBLIC_KEY);
    assert_eq!(secret(&encoded, Encoding::Base64).read(), is_key);
}

// RG-87 : la limite exacte de chaque algorithme. RG-83 : l'espace est signalé, en texte seulement.
#[test]
fn a_weak_secret_is_reported() {
    for (algorithm, minimum) in [
        (Algorithm::Hs256, 32),
        (Algorithm::Hs384, 48),
        (Algorithm::Hs512, 64),
    ] {
        let notes = |size| secret(&"x".repeat(size), Encoding::Text).notes(algorithm);
        assert_eq!(notes(minimum), SecretNotes::default());
        let too_short = Some((minimum - 1, minimum));
        assert_eq!(notes(minimum - 1).too_short, too_short);
        // Rien n'est saisi : il n'y a rien à dire.
        assert_eq!(notes(0), SecretNotes::default());
    }
    let spaced = |text, encoding| secret(text, encoding).notes(Algorithm::None);
    assert!(spaced(" a", Encoding::Text).has_outer_space);
    assert!(spaced("a \n", Encoding::Text).has_outer_space);
    assert!(!spaced("a b\n", Encoding::Text).has_outer_space);
    assert!(!spaced(" YQ ", Encoding::Base64).has_outer_space);
}
