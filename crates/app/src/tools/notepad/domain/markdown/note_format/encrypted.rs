//! Une note chiffrée : la version, le nom et le mode en clair, puis la note entière chiffrée par Windows
//! (RG-523, ADR 0053). Sans egui (RG-19).

use base64::{Engine as _, engine::general_purpose::STANDARD};

use super::{
    FormatError, HEADER_END, Note,
    reader::{Header, lines_of, read_body, read_header},
    writer::write_header,
};
use crate::system::user_secret;

#[cfg(test)]
#[path = "encrypted_test.rs"]
mod encrypted_test;

/// Une appli d'avant le chiffrement refuse cette version, et ne modifie donc pas la note. Le texte chiffré a
/// son propre en-tête, avec la version des notes ordinaires.
pub(super) const VERSION: u32 = 4;

/// `clear` : la note au format habituel. RG-525 : `None` si Windows refuse.
pub(super) fn write(note: &Note, clear: String) -> Option<String> {
    let sealed = user_secret::protect(clear.as_bytes())?;
    // Une note de 50 Mo : elle n'est jamais en trois exemplaires.
    drop(clear);
    let mut out = String::with_capacity(sealed.len() / 3 * 4 + note.name.len() + 64);
    write_header(&mut out, VERSION, note);
    out.push_str(&format!("{HEADER_END}\n"));
    STANDARD.encode_string(&sealed, &mut out);
    out.push('\n');
    Some(out)
}

/// `lines` : ce qui suit l'en-tête. RG-533 : une erreur si Windows refuse, ou si le fichier est abîmé.
pub(super) fn read<'a>(
    header: Header,
    lines: impl Iterator<Item = &'a str>,
) -> Result<Note, FormatError> {
    let sealed: String = lines.collect();
    let sealed = STANDARD.decode(sealed.trim_end());
    let clear = sealed
        .ok()
        .and_then(|sealed| user_secret::unprotect(&sealed));
    let clear = clear.and_then(|clear| String::from_utf8(clear).ok());
    let inside = read_clear(clear.ok_or(FormatError::Undecipherable)?.as_bytes())?;
    Ok(Note {
        // Celui de la liste.
        name: header.name,
        // RG-528 : le mode chiffré avec le texte compte, pas celui qui est lisible.
        protection: inside.protection.or_stricter(header.protection),
        ..inside
    })
}

/// Ce que rend `write_clear` : le texte d'une note chiffrée, avec son mode dans l'en-tête.
pub fn read_clear(clear: &[u8]) -> Result<Note, FormatError> {
    let clear = str::from_utf8(clear).map_err(|_| FormatError::NotANote)?;
    let mut lines = lines_of(clear);
    let header = read_header(&mut lines)?;
    Ok(Note {
        protection: header.protection,
        ..read_body(header, lines)
    })
}
