use super::*;
use crate::tools::jwt::domain::{
    analysis::{JsonError, Request, run},
    signing::{
        key::{KeyProblem, KeyType, key_test as keys},
        secret::Secret,
        signature::{Obstacle, Signature},
    },
    token::{dates::Lifetime, json::Position, token_test::fake},
};

const HS256: &str = r#"{"alg":"HS256","typ":"JWT"}"#;

fn text(text: &str) -> Text {
    Text {
        text: text.to_owned(),
        format: false,
    }
}

/// Un JSON modifié à partir de `base`.
fn edited(base: &str, header: &str, content: &str) -> Edited {
    Edited {
        base: base.to_owned(),
        header: text(header),
        content: Some(text(content)),
        ..Edited::default()
    }
}

/// Calcule la page quand `shown` est affiché.
fn compute(shown: &str, secret: &str, edited: Option<Edited>) -> Report {
    let secret = Secret {
        text: secret.to_owned(),
        ..Secret::default()
    };
    compute_with(shown, secret, edited)
}

/// La même chose, avec une clé PEM.
fn compute_with_key(shown: &str, key: &str, edited: Option<Edited>) -> Report {
    let secret = Secret {
        key: key.to_owned(),
        ..Secret::default()
    };
    compute_with(shown, secret, edited)
}

fn compute_with(shown: &str, secret: Secret, edited: Option<Edited>) -> Report {
    let request = Request {
        token: shown.to_owned(),
        secret,
        listed: Named::Known(Algorithm::Hs256),
        edited,
    };
    run(request, &Cancel::default()).expect("not cancelled")
}

/// Modifie un token affiché.
fn change(token: &str, header: &str, content: &str, secret: &str) -> Report {
    compute(token, secret, Some(edited(token, header, content)))
}

fn new_token(report: &Report) -> &str {
    report.token.as_deref().expect("a token")
}

/// L'état d'un token quand il est collé, sans rien savoir de son histoire.
fn state_when_pasted(token: &str, secret: &str) -> Option<Signature> {
    compute(token, secret, None).signature
}

fn parts(token: &str) -> [&str; 3] {
    let parts: Vec<_> = token.split('.').collect();
    parts.try_into().expect("three parts")
}

// RG-105, RG-106 : signé de nouveau avec une clé, ancienne signature sans clé.
#[test]
fn a_changed_token_is_signed_or_stale() {
    let token = fake(HS256, "{\"a\":1}");
    let signed = change(&token, HS256, "{\"a\":2}", "secret");
    assert_eq!(signed.signature, Some(Signature::Valid));
    assert!(signed.is_signed && signed.up_to_date);
    let state = state_when_pasted(new_token(&signed), "secret");
    assert_eq!(state, Some(Signature::Valid));

    let stale = change(&token, HS256, "{\"a\":2}", "");
    assert_eq!(stale.signature, Some(Signature::Stale));
    assert!(!stale.is_signed && stale.up_to_date);
    let [header, content, signature] = parts(new_token(&stale));
    let [old_header, old_content, old_signature] = parts(&token);
    assert_eq!((header, signature), (old_header, old_signature));
    assert_ne!(content, old_content);

    // RG-81 : une clé collée comme secret ne signe rien.
    let key = "-----BEGIN PUBLIC KEY-----";
    let stale = change(&token, HS256, "{\"a\":2}", key);
    assert_eq!(stale.signature, Some(Signature::Stale));
}

// RG-109 : le token ne bouge pas, même avec une clé qui n'est pas la sienne (RG-107).
#[test]
fn formatting_never_changes_the_token() {
    // Le contenu d'origine a ses propres espaces.
    let token = format!("Bearer {}", fake(HS256, "{ \"a\":1 }"));
    for secret in ["", "secret"] {
        let report = change(&token, HS256, "{\n\n  \"a\" : 1\n}", secret);
        assert_eq!(new_token(&report), token);
        assert!(report.up_to_date && !report.is_signed);
    }
    let invalid = change(&token, HS256, "{\"a\":1}", "secret");
    assert_eq!(invalid.signature, Some(Signature::Invalid));
    // Modifié puis revenu au départ : le token d'origine revient aussi.
    let other = change(&token, HS256, "{\"a\":2}", "");
    let edited = edited(&token, HS256, "{\"a\":1}");
    let back = compute(new_token(&other), "", Some(edited));
    assert_eq!(new_token(&back), token);
    assert_eq!(back.signature, Some(Signature::NotVerified));
}

// RG-94, RG-95 : signé sans mise en forme, et sans rien changer d'autre.
#[test]
fn the_signed_json_is_the_one_on_screen() {
    let content = "{\n  \"z\": 1e400,\n  \"a\": \"é \\u00e9 /\",\n  \"exp\": 1,\n  \"exp\": 12345678901234567890\n}";
    let report = change("", HS256, content, "secret");
    let [_, part, _] = parts(new_token(&report));
    let bytes = token::decode(part, &Cancel::default()).expect("not cancelled");
    let expected = r#"{"z":1e400,"a":"é \u00e9 /","exp":1,"exp":12345678901234567890}"#;
    assert_eq!(bytes.expect("base64"), expected.as_bytes());
    // Relu et remis en forme, c'est le même texte.
    let read = compute(new_token(&report), "", None);
    assert_eq!(read.content.text.as_deref(), Some(content));
}

// RG-107 : la clé ne signe un token collé que si je le demande.
#[test]
fn a_pasted_token_is_signed_only_when_asked() {
    let token = fake(HS256, "{ \"a\":1 }");
    let mut edited = edited(&token, HS256, "{\"a\":1}");
    edited.signs = true;
    let report = compute(&token, "secret", Some(edited));
    assert_eq!(report.signature, Some(Signature::Valid));
    // Seule la signature change.
    let [header, content, signature] = parts(new_token(&report));
    let [old_header, old_content, old_signature] = parts(&token);
    assert_eq!((header, content), (old_header, old_content));
    assert_ne!(signature, old_signature);
}

// RG-105 : une fois signé ici, le token suit le secret. Sans secret, il garde sa signature.
#[test]
fn a_token_signed_here_follows_the_secret() {
    let token = fake(HS256, "{\"a\":1}");
    let first = change(&token, HS256, "{\"a\":2}", "un");
    let first = new_token(&first);
    let again = |secret| {
        let mut edited = edited(first, HS256, "{\"a\":2}");
        edited.is_base_signed_here = true;
        compute(first, secret, Some(edited))
    };
    let second = again("deux");
    assert_eq!(second.signature, Some(Signature::Valid));
    assert_ne!(new_token(&second), first);
    let without = again("");
    assert_eq!(new_token(&without), first);
    assert_eq!(without.signature, Some(Signature::NotVerified));
}

// RG-110, RG-111 : l'en-tête est créé, et la signature attend le secret.
#[test]
fn a_content_alone_makes_a_token() {
    let to_sign = change("", "", "{\"a\":1}", "");
    let header = "{\n  \"alg\": \"HS256\",\n  \"typ\": \"JWT\"\n}";
    assert_eq!(to_sign.header.text.as_deref(), Some(header));
    assert_eq!(to_sign.signature, Some(Signature::ToSign));
    assert!(new_token(&to_sign).ends_with('.'));
    assert!(!to_sign.is_content_created);

    let shown = new_token(&to_sign);
    let signed = compute(shown, "secret", Some(edited("", header, "{\"a\":1}")));
    assert_eq!(signed.signature, Some(Signature::Valid));
    // Le secret effacé : de nouveau « À signer ».
    let shown = new_token(&signed);
    let cleared = compute(shown, "", Some(edited("", header, "{\"a\":1}")));
    assert_eq!(cleared.signature, Some(Signature::ToSign));
}

// RG-110 : un en-tête seul reçoit un contenu vide. Un contenu que j'efface n'est pas recréé.
#[test]
fn a_header_alone_makes_an_empty_content() {
    let mut header_only = edited("", "{\"alg\":\"none\"}", "");
    header_only.creates_content = true;
    let report = compute("", "", Some(header_only));
    assert_eq!(report.content.text.as_deref(), Some("{}"));
    assert!(report.is_content_created);
    assert_eq!(parts(new_token(&report))[2], "");

    let erased = compute("", "", Some(edited("", HS256, "")));
    assert_eq!((erased.token, erased.content.error), (None, None));
    let token = fake(HS256, "{}");
    let erased = change(&token, HS256, "", "");
    assert_eq!(erased.content.error, Some(JsonError::NotAnObject));
    assert!(!erased.up_to_date);
}

// RG-90, RG-91 : la liste écrit `alg`. Avec `none`, trois parties, la dernière vide.
#[test]
fn choosing_an_algorithm_rewrites_the_header() {
    let token = fake(HS256, "{\"a\":1}");
    let choose = |algorithm| {
        let mut edited = edited(&token, HS256, "{\"a\":1}");
        edited.algorithm = Some(algorithm);
        compute(&token, "secret", Some(edited))
    };
    for algorithm in [Algorithm::Hs384, Algorithm::Hs512] {
        let report = choose(algorithm);
        assert_eq!(report.algorithm, Some(Named::Known(algorithm)));
        let header = report.header.text.as_deref().expect("a new header");
        assert!(header.contains(algorithm.name()));
        assert_eq!(report.signature, Some(Signature::Valid));
    }
    let none = choose(Algorithm::None);
    assert_eq!(none.signature, Some(Signature::Unsigned));
    assert_eq!(none.problem, None);
    assert_eq!(parts(new_token(&none))[2], "");
    // Dans une page vide, il sert à créer l'en-tête.
    let mut generated = edited("", "", "{}");
    generated.algorithm = Some(Algorithm::Hs512);
    let report = compute("", "", Some(generated));
    assert_eq!(report.algorithm, Some(Named::Known(Algorithm::Hs512)));
}

// RG-93 : la ligne et la colonne, et le token reste au dernier état correct.
#[test]
fn an_invalid_json_leaves_the_token_alone() {
    let token = fake(HS256, "{\"a\":1}");
    let wrong = change(&token, HS256, "{\n  \"a\": x\n}", "secret");
    let position = Position { line: 2, column: 8 };
    assert_eq!(wrong.content.error, Some(JsonError::At(position)));
    assert_eq!((wrong.token, wrong.up_to_date), (None, false));
    // RG-79 : l'état reste celui du token affiché, avec la clé affichée.
    assert_eq!(wrong.signature, Some(Signature::Invalid));

    let stale = change(&token, HS256, "{\"a\":2}", "");
    let shown = new_token(&stale);
    let wrong = compute(shown, "", Some(edited(&token, HS256, "{")));
    assert_eq!(wrong.signature, Some(Signature::Stale));
}

// RG-114 : un JSON incorrect n'est pas touché, l'autre est quand même mis en forme.
#[test]
fn formatting_leaves_an_invalid_json_alone() {
    let mut edited = edited("", "{\"a\":1}", "{\"a\":  x}");
    edited.header.format = true;
    edited.content.as_mut().expect("a content").format = true;
    let report = compute("", "", Some(edited));
    assert_eq!(report.header.text.as_deref(), Some("{\n  \"a\": 1\n}"));
    assert_eq!(report.content.text.as_deref(), Some("{\"a\":  x}"));
}

// RG-72, RG-101 : un contenu en texte est signé tel quel. Un token chiffré ne se refait pas.
#[test]
fn a_content_that_is_not_json_is_kept() {
    let token = fake(HS256, "bonjour");
    let header_only = |base: &str, header: &str| Edited {
        base: base.to_owned(),
        header: text(header),
        ..Edited::default()
    };
    let other = Some(header_only(&token, "{\"alg\":\"HS512\"}"));
    let report = compute(&token, "secret", other);
    assert_eq!(report.signature, Some(Signature::Valid));
    assert_eq!(parts(new_token(&report))[1], parts(&token)[1]);

    let encrypted = "eyJhbGciOiJSU0EtT0FFUCJ9.a.b.c.d";
    let same = Some(header_only(encrypted, "{\"alg\": \"RSA-OAEP\"}"));
    let report = compute(encrypted, "", same);
    assert_eq!(new_token(&report), encrypted);
    let other = compute(encrypted, "", Some(header_only(encrypted, HS256)));
    assert_eq!((other.token, other.up_to_date), (None, false));
}

// RG-126 : les dates sont écrites, y compris dans une page vide. Un JSON incorrect n'est pas touché.
#[test]
fn dates_are_written_in_the_content() {
    let with_dates = |content| {
        let mut edited = edited("", "", content);
        edited.lifetime = Some((Lifetime::OneHour, 1000));
        compute("", "", Some(edited))
    };
    for content in ["", "{}", "{\"exp\":5}"] {
        let report = with_dates(content);
        let text = report.content.text.as_deref().expect("a new content");
        assert!(text.contains("\"iat\": 1000"), "{text}");
        assert!(text.contains("\"exp\": 4600"), "{text}");
        assert_eq!(report.content.dates.len(), 2);
        assert_eq!(report.signature, Some(Signature::ToSign));
    }
    assert_eq!(with_dates("{\"a\":").content.text, None);
}

const PS256: &str = r#"{"alg":"PS256","typ":"JWT"}"#;

// RG-105, RG-109, RG-171 : une signature `PS…` contient une part de hasard. Elle ne change que si le
// token ou la clé change, même quand le calcul est refait.
#[test]
fn a_random_signature_stays_until_something_changes() {
    let pasted = fake(PS256, "{\"a\":0}");
    // Un token généré, puis un token collé et modifié.
    for base in ["", &pasted] {
        let page = |content: &str| Some(edited(base, PS256, content));
        let first = compute_with_key("", keys::RSA, page("{\"a\":1}"));
        assert_eq!(first.signature, Some(Signature::Valid));
        let token = new_token(&first);
        for content in ["{\"a\":1}", "{ \"a\" : 1 }"] {
            let again = compute_with_key(token, keys::RSA, page(content));
            assert_eq!(new_token(&again), token);
            assert_eq!(again.signature, Some(Signature::Valid));
        }
        let changed = compute_with_key(token, keys::RSA, page("{\"a\":2}"));
        assert_ne!(parts(new_token(&changed))[2], parts(token)[2]);
        assert_eq!(changed.signature, Some(Signature::Valid));
        // Une autre clé signe de nouveau.
        let other = compute_with_key(token, keys::RSA_1024, page("{\"a\":1}"));
        assert_ne!(new_token(&other), token);
        assert_eq!(other.signature, Some(Signature::Valid));
    }
}

// RG-96, RG-106, RG-111 : une clé publique vérifie, mais ne signe jamais.
#[test]
fn a_public_key_never_signs() {
    let header = r#"{"alg":"ES256","typ":"JWT"}"#;
    let page = |base: &str, content: &str| Some(edited(base, header, content));
    let signed = compute_with_key("", keys::P256, page("", "{\"a\":1}"));
    let token = new_token(&signed);
    let read = compute_with_key(token, keys::P256_PUBLIC, None);
    assert_eq!(read.signature, Some(Signature::Valid));

    let stale = compute_with_key(token, keys::P256_PUBLIC, page(token, "{\"a\":2}"));
    assert_eq!(stale.signature, Some(Signature::Stale));
    assert!(!stale.is_signed);
    assert_eq!(parts(new_token(&stale))[2], parts(token)[2]);

    let to_sign = compute_with_key("", keys::P256_PUBLIC, page("", "{\"a\":1}"));
    assert_eq!(to_sign.signature, Some(Signature::ToSign));
    assert!(new_token(&to_sign).ends_with('.'));
}

// RG-76, RG-79 : une clé d'un autre type ne signe rien et ne vérifie rien. La raison est donnée.
#[test]
fn a_key_of_the_wrong_type_is_explained() {
    let problem = KeyProblem::WrongType {
        expected: KeyType::Rsa,
        found: KeyType::Ed25519,
    };
    let token = fake(PS256, "{\"a\":1}");
    let read = compute_with_key(&token, keys::ED25519, None);
    let impossible = Signature::Impossible(Obstacle::Key(problem));
    assert_eq!(read.signature, Some(impossible));
    assert_eq!(read.key.problem, Some(problem));
    let changed = Some(edited(&token, PS256, "{\"a\":2}"));
    let changed = compute_with_key(&token, keys::ED25519, changed);
    assert_eq!(changed.signature, Some(Signature::Stale));
}
