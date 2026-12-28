use super::*;

fn read(header: &str) -> Announced {
    announced(header, &Cancel::default()).expect("not cancelled")
}

// RG-77, RG-80 : `none` s'écrit de toutes les façons, les autres d'une seule.
#[test]
fn an_algorithm_is_found_by_its_name() {
    for algorithm in Algorithm::ALL {
        let header = new_header(algorithm);
        assert_eq!(read(&header).algorithm, Named::Known(algorithm));
    }
    for name in ["None", "NONE", "nOnE", "n\\u006fne"] {
        let header = format!("{{\"alg\":\"{name}\"}}");
        let none = Named::Known(Algorithm::None);
        assert_eq!(read(&header).algorithm, none, "{name}");
    }
    for header in [
        r#"{"alg":"hs256"}"#,
        r#"{"alg":"rs256"}"#,
        r#"{"alg":"ES256K"}"#,
        r#"{"alg":"EDDSA"}"#,
        r#"{"alg":["HS256"]}"#,
        r#"{"alg":null}"#,
        r#"{"alg":""}"#,
    ] {
        assert_eq!(read(header).algorithm, Named::Unsupported, "{header}");
    }
    for header in ["", "{}", "[1]", "{\"alg\":", r#"{"o":{"alg":"HS256"}}"#] {
        assert_eq!(read(header).algorithm, Named::Missing, "{header}");
    }
    // RG-71 : en double, le dernier compte.
    let twice = r#"{"alg":"none","alg":"HS384"}"#;
    assert_eq!(read(twice).algorithm, Named::Known(Algorithm::Hs384));
}

// RG-82 : seulement au premier niveau.
#[test]
fn a_critical_header_is_seen() {
    assert!(read(r#"{"alg":"HS256","crit":["b64"],"b64":false}"#).is_critical);
    assert!(!read(r#"{"alg":"HS256","o":{"crit":[]}}"#).is_critical);
}

// RG-90 : ce qui est écrit dans l'en-tête est ce qui y est relu.
#[test]
fn a_written_algorithm_is_read_back() {
    let header = r#"{"kid":"1","alg":"HS256","typ":"JWT"}"#;
    let cancel = Cancel::default();
    let written = write(header, Algorithm::None, &cancel).expect("not cancelled");
    assert_eq!(written, r#"{"kid":"1","alg":"none","typ":"JWT"}"#);
    let added = write("{}", Algorithm::Hs512, &cancel).expect("not cancelled");
    assert_eq!(read(&added).algorithm, Named::Known(Algorithm::Hs512));
}
