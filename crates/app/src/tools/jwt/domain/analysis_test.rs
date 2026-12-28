use super::{
    super::{dates::DateValue, token::token_test::fake},
    *,
};

const HS256: &str = r#"{"alg":"HS256","typ":"JWT"}"#;
/// RFC 7515, annexe A.1.
const RFC_SIGNED: &str = "eyJ0eXAiOiJKV1QiLA0KICJhbGciOiJIUzI1NiJ9.eyJpc3MiOiJqb2UiLA0KICJleHAiOjEzMDA4MTkzODAsDQogImh0dHA6Ly9leGFtcGxlLmNvbS9pc19yb290Ijp0cnVlfQ.dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
/// RFC 7515, annexe A.5.
const RFC_UNSIGNED: &str = "eyJhbGciOiJub25lIn0.eyJpc3MiOiJqb2UiLA0KICJleHAiOjEzMDA4MTkzODAsDQogImh0dHA6Ly9leGFtcGxlLmNvbS9pc19yb290Ijp0cnVlfQ.";
/// RFC 7516, annexe A.1 : seul l'en-tête compte ici, les autres parties sont raccourcies.
const RFC_ENCRYPTED: &str = "eyJhbGciOiJSU0EtT0FFUCIsImVuYyI6IkEyNTZHQ00ifQ.OKOawDo13gRp2ojaHV7LFpZcgV7T6DVZ.48V1_ALb6US04U3b.5eym8TW_c8SuK0ltJ3rpYIzOeDQz7TALvtu6UG9oMo4vpzs9tX_EFShS8iB7j6jiSdiwkIr3ajwQzaBtQD_A.XFBoMYUZodetZdvTiFvSkQ";

fn read_token(token: &str) -> Report {
    let request = Request {
        token: token.to_owned(),
        edited: None,
    };
    run(request, &Cancel::default()).expect("not cancelled")
}

fn edit(token: &str, header: &str, content: Option<&str>, format: bool) -> Report {
    let text = |text: &str| Text {
        text: text.to_owned(),
        format,
    };
    let request = Request {
        token: token.to_owned(),
        edited: Some(Edited {
            header: text(header),
            content: content.map(text),
        }),
    };
    run(request, &Cancel::default()).expect("not cancelled")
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
    assert_eq!(edit("", "", Some(""), false).header.error, None);
}

// RG-93, RG-109 : seule la mise en forme peut changer sans rendre le token « pas à jour ».
#[test]
fn an_edited_json_is_compared_to_the_token() {
    let token = fake(HS256, "{\"a\":1,\"b\":2}");
    let content = "{ \"a\" : 1,\n\n \"b\": 2 }";
    let same = edit(&token, HS256, Some(content), false);
    assert!(same.up_to_date);
    // Pendant la frappe, le texte n'est pas touché (RG-113).
    assert_eq!(same.content.text, None);

    for changed in ["{\"a\":1,\"b\":3}", "{\"b\":2,\"a\":1}", "{\"a\":1,"] {
        let report = edit(&token, HS256, Some(changed), false);
        assert!(!report.up_to_date, "{changed}");
    }
    assert!(!edit(&token, "{}", Some(content), false).up_to_date);
    // RG-72 : le contenu n'est pas du JSON, donc pas modifiable. Seul l'en-tête est comparé.
    let text = fake(HS256, "bonjour");
    assert!(edit(&text, HS256, None, false).up_to_date);

    let wrong = edit(&token, HS256, Some("{\n  \"a\": x\n}"), false);
    let position = Position { line: 2, column: 8 };
    assert_eq!(wrong.content.error, Some(JsonError::At(position)));
}

// RG-114 : un JSON incorrect n'est pas touché, l'autre est quand même mis en forme.
#[test]
fn formatting_leaves_an_invalid_json_alone() {
    let report = edit("", "{\"a\":1}", Some("{\"a\":  x}"), true);
    assert_eq!(report.header.text.as_deref(), Some("{\n  \"a\": 1\n}"));
    assert_eq!(report.content.text.as_deref(), Some("{\"a\":  x}"));
}

// RG-145
#[test]
fn a_cancelled_reading_stops() {
    let request = Request {
        token: RFC_SIGNED.to_owned(),
        edited: None,
    };
    assert_eq!(
        run(request, &crate::core::worker::cancelled()),
        Err(Cancelled)
    );
}
