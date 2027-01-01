use super::*;
use crate::tools::jwt::domain::token::{dates::DateValue, token_test::fake};

const HS256: &str = r#"{"alg":"HS256","typ":"JWT"}"#;
/// RFC 7515, annexe A.1.
const RFC_SIGNED: &str = "eyJ0eXAiOiJKV1QiLA0KICJhbGciOiJIUzI1NiJ9.eyJpc3MiOiJqb2UiLA0KICJleHAiOjEzMDA4MTkzODAsDQogImh0dHA6Ly9leGFtcGxlLmNvbS9pc19yb290Ijp0cnVlfQ.dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
/// RFC 7515, annexe A.5.
const RFC_UNSIGNED: &str = "eyJhbGciOiJub25lIn0.eyJpc3MiOiJqb2UiLA0KICJleHAiOjEzMDA4MTkzODAsDQogImh0dHA6Ly9leGFtcGxlLmNvbS9pc19yb290Ijp0cnVlfQ.";
/// RFC 7516, annexe A.1 : seul l'en-tête compte ici, les autres parties sont raccourcies.
const RFC_ENCRYPTED: &str = "eyJhbGciOiJSU0EtT0FFUCIsImVuYyI6IkEyNTZHQ00ifQ.OKOawDo13gRp2ojaHV7LFpZcgV7T6DVZ.48V1_ALb6US04U3b.5eym8TW_c8SuK0ltJ3rpYIzOeDQz7TALvtu6UG9oMo4vpzs9tX_EFShS8iB7j6jiSdiwkIr3ajwQzaBtQD_A.XFBoMYUZodetZdvTiFvSkQ";

fn read_token(token: &str) -> Report {
    run(request(token), &Cancel::default()).expect("not cancelled")
}

fn request(token: &str) -> Request {
    Request {
        token: token.to_owned(),
        secret: Secret::default(),
        listed: Named::Known(Algorithm::Hs256),
        edited: None,
    }
}

// F-23, RG-70 : l'exemple officiel est lu et mis en forme.
#[test]
fn the_rfc_example_is_read() {
    let report = read_token(RFC_SIGNED);
    assert_eq!(report.problem, None);
    assert_eq!(report.signature, Some(Signature::NotVerified));
    assert!(report.up_to_date);
    assert_eq!(
        report.header.text.as_deref(),
        Some("{\n  \"typ\": \"JWT\",\n  \"alg\": \"HS256\"\n}")
    );
    assert_eq!(
        report.content.text.as_deref(),
        Some(
            "{\n  \"iss\": \"joe\",\n  \"exp\": 1300819380,\n  \"http://example.com/is_root\": true\n}"
        )
    );
    assert_eq!(report.content.dates.len(), 1);
    assert_eq!(report.content.dates[0].line, 3);
}

// RG-73 : chaque date connue a sa bulle, à sa ligne. Seulement au premier niveau du contenu.
#[test]
fn every_known_date_is_marked() {
    let content = r#"{"exp":1,"nbf":2,"iat":3,"auth_time":4,"updated_at":5,"o":{"exp":6},"n":7}"#;
    let dates = read_token(&fake(HS256, content)).content.dates;
    let found: Vec<_> = dates
        .iter()
        .map(|mark| (mark.name, mark.line, mark.value))
        .collect();
    let expected = [
        ("exp", 2, DateValue::At(1)),
        ("nbf", 3, DateValue::At(2)),
        ("iat", 4, DateValue::At(3)),
        ("auth_time", 5, DateValue::At(4)),
        ("updated_at", 6, DateValue::At(5)),
    ];
    assert_eq!(found, expected);
    assert_eq!(read_token(&fake("{\"exp\":1}", "{}")).header.dates, []);
}

// RG-77 : « Non signé », quelles que soient les majuscules, ou avec une signature vide.
#[test]
fn unsigned_tokens_are_never_called_not_verified() {
    let unsigned = Some(Signature::Unsigned);
    assert_eq!(read_token(RFC_UNSIGNED).signature, unsigned);
    for name in ["none", "None", "NONE", "n\\u006fne"] {
        let token = fake(&format!("{{\"alg\":\"{name}\"}}"), "{}");
        assert_eq!(read_token(&token).signature, unsigned, "{name}");
    }
    let signed = fake(HS256, "{}");
    let emptied = signed.trim_end_matches("ZmF1c3Nl");
    assert_eq!(read_token(emptied).signature, unsigned);
}

// RG-101 : reconnu comme chiffré, en-tête affiché, sans erreur.
#[test]
fn an_encrypted_token_shows_its_header() {
    let report = read_token(RFC_ENCRYPTED);
    assert_eq!(report.problem, None);
    assert_eq!(report.kind, ContentKind::Encrypted);
    assert_eq!(report.signature, None);
    let header = report.header.text.unwrap_or_default();
    assert!(header.contains("RSA-OAEP"));
    assert_eq!(report.content.text.as_deref(), Some(""));
}

// RG-72
#[test]
fn a_content_that_is_not_json_is_text_or_bytes() {
    let text = read_token(&fake(HS256, "bonjour é\nsuite"));
    assert_eq!(text.kind, ContentKind::Text);
    assert_eq!(text.content.text.as_deref(), Some("bonjour é\nsuite"));
    assert_eq!(text.content.error, None);

    for bytes in [&[0xff, 0xfe, 0x00][..], &[0x00, 0x01, 0x02][..]] {
        let binary = read_token(&fake(HS256, bytes));
        assert_eq!(binary.kind, ContentKind::Binary(3));
        assert_eq!(binary.content.text.as_deref(), Some(""));
    }
}

// « Erreurs et limites » : la partie concernée est nommée, et le reste est affiché.
#[test]
fn an_unreadable_part_is_named_and_the_others_stay() {
    let token = fake(HS256, "{\"a\":1}");
    let parts: Vec<_> = token.split('.').collect();
    let [header, content, signature] = parts[..] else {
        panic!("three parts");
    };
    let report = read_token(&format!("?.{content}.{signature}"));
    assert_eq!(report.problem, Some(Problem::NotBase64(Part::Header)));
    assert_eq!(report.header.text.as_deref(), Some(""));
    assert_eq!(report.content.text.as_deref(), Some("{\n  \"a\": 1\n}"));

    let report = read_token(&format!("{header}.?.{signature}"));
    assert_eq!(report.problem, Some(Problem::NotBase64(Part::Content)));
    assert!(
        report
            .header
            .text
            .is_some_and(|text| text.contains("HS256"))
    );

    let report = read_token(&format!("{header}.{content}.?"));
    assert_eq!(report.problem, Some(Problem::NotBase64(Part::Signature)));

    let report = read_token(&format!("{header}.{content}"));
    assert_eq!(report.problem, Some(Problem::PartCount(2)));
    assert_eq!(report.signature, None);
    assert_eq!(report.content.text.as_deref(), Some("{\n  \"a\": 1\n}"));

    let report = read_token("n'importe quoi");
    assert_eq!(report.problem, Some(Problem::PartCount(1)));
    assert_eq!(report.header.text.as_deref(), Some(""));

    let report = read_token(&fake("[1]", "{}"));
    assert_eq!(report.header.error, Some(JsonError::NotAnObject));
    let not_text = read_token(&format!("_-8.{content}.{signature}"));
    assert_eq!(not_text.problem, Some(Problem::HeaderNotText));
}

// Effacer le token vide la page, sans erreur.
#[test]
fn an_empty_token_is_not_an_error() {
    for blank in ["", "  \n"] {
        let report = read_token(blank);
        assert_eq!(report.problem, None);
        assert_eq!(report.header.text.as_deref(), Some(""));
        assert_eq!(report.header.error, None);
    }
}

// RG-90 : la liste suit l'en-tête. Un en-tête illisible n'en dit rien.
#[test]
fn the_algorithm_of_the_header_is_reported() {
    let algorithm = |token: &str| read_token(token).algorithm;
    let known = |algorithm| Some(Named::Known(algorithm));
    assert_eq!(algorithm(RFC_SIGNED), known(Algorithm::Hs256));
    assert_eq!(algorithm(RFC_UNSIGNED), known(Algorithm::None));
    let unknown = fake("{\"alg\":\"ES256K\"}", "{}");
    assert_eq!(algorithm(&unknown), Some(Named::Unsupported));
    assert_eq!(algorithm(&fake("{}", "{}")), Some(Named::Missing));
    assert_eq!(algorithm("?.e30.YQ"), None);
}

// RG-87 : sans en-tête, la taille demandée est celle de l'algorithme affiché.
#[test]
fn secret_notes_follow_the_listed_algorithm() {
    for (listed, minimum) in [
        (Named::Known(Algorithm::Hs256), Some(32)),
        (Named::Known(Algorithm::Hs512), Some(64)),
        (Named::Unsupported, None),
    ] {
        let mut request = request("");
        request.listed = listed;
        request.secret.text = "court".to_owned();
        let notes = run(request, &Cancel::default())
            .expect("not cancelled")
            .secret;
        assert_eq!(notes.too_short, minimum.map(|minimum| (5, minimum)));
    }
}

// RG-145
#[test]
fn a_cancelled_reading_stops() {
    let cancel = crate::core::worker::cancelled();
    assert_eq!(run(request(RFC_SIGNED), &cancel), Err(Cancelled));
}
