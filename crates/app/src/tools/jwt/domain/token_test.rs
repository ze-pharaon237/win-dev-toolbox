use base64::engine::general_purpose::URL_SAFE_NO_PAD;

use super::*;

/// Un faux token. La signature n'est jamais vraie : elle n'est pas vérifiée ici.
pub fn fake(header: &str, content: impl AsRef<[u8]>) -> String {
    let header = URL_SAFE_NO_PAD.encode(header);
    let content = URL_SAFE_NO_PAD.encode(content);
    format!("{header}.{content}.ZmF1c3Nl")
}

fn decoded(part: &str) -> Option<Vec<u8>> {
    decode(part, &Cancel::default()).expect("not cancelled")
}

// RG-69
#[test]
fn spaces_new_lines_and_bearer_are_ignored() {
    for text in [
        "a.b.c",
        "  a.b.c \r\n",
        "Bearer a.b.c",
        "bearer\ta.b.c",
        " BEARER  a.\n  b.\n  c",
    ] {
        assert_eq!(clean(text), "a.b.c", "{text}");
    }
    // Sans espace derrière, ce n'est pas le mot « Bearer ».
    assert_eq!(clean("bearera.b.c"), "bearera.b.c");
    assert_eq!(clean("Bearer"), "Bearer");
    assert_eq!(clean("é"), "é");
    assert_eq!(clean(" \n "), "");
}

#[test]
fn only_base64url_is_decoded() {
    assert_eq!(decoded("").as_deref(), Some(&[][..]));
    assert_eq!(decoded("_-8").as_deref(), Some(&[0xff, 0xef][..]));
    for wrong in ["a", "ab+/", "YQ==", "é", "a b"] {
        assert_eq!(decoded(wrong), None, "{wrong}");
    }
}

// Décoder et encoder se font par morceaux : la jonction ne doit rien changer.
#[test]
fn a_long_part_is_handled_like_a_short_one() {
    for size in [ENCODE_CHUNK + 1, CHUNK - 1, CHUNK, CHUNK + 1, 3 * CHUNK + 2] {
        let bytes: Vec<u8> = (0..size).map(|index| (index % 251) as u8).collect();
        let part = URL_SAFE_NO_PAD.encode(&bytes);
        assert_eq!(encode(&bytes, &Cancel::default()), Ok(part.clone()));
        assert_eq!(decoded(&part), Some(bytes), "{size}");
    }
}

// RG-145
#[test]
fn a_cancelled_decoding_stops() {
    let cancel = crate::core::worker::cancelled();
    assert_eq!(decode("YQ", &cancel), Err(Cancelled));
}
