//! Le texte d'un token : le nettoyer, le couper et décoder ses parties (F-23). Sans egui (RG-19).

use base64::{
    Engine as _, alphabet,
    engine::general_purpose::{GeneralPurpose, GeneralPurposeConfig, NO_PAD},
};

use crate::core::worker::{Cancel, Cancelled};

#[cfg(test)]
#[path = "token_test.rs"]
pub mod token_test;

/// Base64URL sans « = », comme le demande la RFC 7515. Les derniers bits inutilisés sont ignorés,
/// comme le font la plupart des bibliothèques.
const BASE64URL: GeneralPurpose = GeneralPurpose::new(&alphabet::URL_SAFE, CONFIG);
const CONFIG: GeneralPurposeConfig = NO_PAD.with_decode_allow_trailing_bits(true);

/// Un multiple de 4 : chaque morceau se décode seul.
const CHUNK: usize = 64 * 1024;

const SCHEME: &str = "bearer";

/// RG-69 : sans espaces, sans retours à la ligne et sans « Bearer » au début.
pub fn clean(text: &str) -> String {
    let text = text.trim_start();
    let token = match text.split_at_checked(SCHEME.len()) {
        Some((scheme, rest))
            if scheme.eq_ignore_ascii_case(SCHEME) && rest.starts_with(char::is_whitespace) =>
        {
            rest
        }
        _ => text,
    };
    token.split_whitespace().collect()
}

/// Rend `None` si le texte n'est pas du Base64URL.
pub fn decode(part: &str, cancel: &Cancel) -> Result<Option<Vec<u8>>, Cancelled> {
    let mut bytes = Vec::with_capacity(part.len() / 4 * 3 + 3);
    for chunk in part.as_bytes().chunks(CHUNK) {
        cancel.check()?;
        if BASE64URL.decode_vec(chunk, &mut bytes).is_err() {
            return Ok(None);
        }
    }
    Ok(Some(bytes))
}
