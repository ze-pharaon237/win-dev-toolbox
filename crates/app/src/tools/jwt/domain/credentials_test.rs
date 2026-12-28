use super::{
    super::{
        key::{KeyType, key_test as keys},
        secret::SecretProblem,
    },
    *,
};

fn credentials(secret: &str, key: &str) -> Credentials {
    Credentials::from(Secret {
        text: secret.to_owned(),
        key: key.to_owned(),
        ..Secret::default()
    })
}

// RG-81, RG-112 : chaque algorithme prend ce qui est à sa place, et rien d'autre.
#[test]
fn an_algorithm_only_uses_its_own_field() {
    let both = credentials("secret", keys::RSA);
    let used = |algorithm| both.for_algorithm(algorithm).ok().flatten();
    for algorithm in Algorithm::ALL {
        let is_right = match (algorithm.needs(), used(algorithm)) {
            (Needs::Nothing, None) => true,
            (Needs::Secret, Some(Credential::Secret(bytes))) => bytes == b"secret",
            (Needs::Key(KeyType::Rsa), Some(Credential::Key(_))) => true,
            // Refusée : ce n'est pas le bon type.
            (Needs::Key(expected), None) => expected != KeyType::Rsa,
            _ => false,
        };
        assert!(is_right, "{algorithm:?}");
    }
    // Rien dans le bon champ : ce que contient l'autre ne sert pas.
    for (secret, key, algorithm) in [
        ("secret", "", Algorithm::Rs256),
        ("", keys::RSA, Algorithm::Hs256),
    ] {
        let found = credentials(secret, key);
        assert!(matches!(found.for_algorithm(algorithm), Ok(None)));
    }
    let key_as_secret = credentials(keys::RSA_PUBLIC, "");
    let refused = key_as_secret.for_algorithm(Algorithm::Hs256).err();
    assert_eq!(refused, Some(Obstacle::Secret(SecretProblem::IsKey)));
}

// RG-85, RG-87 : seul le champ affiché est jugé.
#[test]
fn only_the_field_in_use_is_reported() {
    let both = credentials("court", "pas une clé");
    let (secret, key) = both.notes(Algorithm::Hs256);
    assert!(secret.too_short.is_some());
    assert_eq!(key, KeyNotes::default());
    let (secret, key) = both.notes(Algorithm::Es256);
    assert_eq!(secret, SecretNotes::default());
    assert_eq!(key.problem, Some(KeyProblem::Unreadable));
    let (secret, key) = both.notes(Algorithm::None);
    assert_eq!((secret, key), Default::default());
}

// RG-76 : une dernière lettre changée se voit, même quand elle ne change aucun octet.
#[test]
fn a_changed_last_letter_is_seen() {
    let cancel = Cancel::default();
    let found = credentials("", keys::ED25519);
    let credential = found.for_algorithm(Algorithm::EdDsa).ok().flatten();
    let credential = credential.expect("a key");
    let bytes = credential.sign(Algorithm::EdDsa, "a.b", &cancel);
    let bytes = bytes.expect("not cancelled").expect("a signature");
    let signature = token::encode(&bytes, &cancel).expect("not cancelled");
    let verifies = |signature: &str| {
        let verified = credential.verifies(Algorithm::EdDsa, "a.b", signature, &cancel);
        verified.expect("not cancelled")
    };
    assert!(verifies(&signature));
    // 64 octets : la dernière lettre n'a que deux bits utiles.
    let last = signature.chars().last().expect("not empty");
    let next = char::from(last as u8 + 1);
    let other = format!("{}{next}", &signature[..signature.len() - 1]);
    let decode = |text: &str| token::decode(text, &cancel).expect("not cancelled");
    assert_eq!(decode(&other), decode(&signature));
    assert!(!verifies(&other));
    assert!(!verifies("é"));
}
