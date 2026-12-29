//! Une valeur en clair dans un YAML, entre guillemets si besoin (RG-208). Sans egui (RG-19).

use std::fmt::Write as _;

#[cfg(test)]
#[path = "yaml_text_test.rs"]
mod yaml_text_test;

/// Sans guillemets, le YAML d'Ansible y lit autre chose que du texte.
const RESERVED: [&str; 9] = ["y", "n", "yes", "no", "on", "off", "true", "false", "null"];

/// Ansible relit exactement `text`.
pub fn write(text: &str) -> String {
    if is_plain(text) {
        text.to_owned()
    } else {
        quote(text)
    }
}

/// Dans le doute, des guillemets : ils ne changent jamais la valeur.
fn is_plain(text: &str) -> bool {
    let is_allowed = |byte: u8| byte.is_ascii_alphanumeric() || b"_-./".contains(&byte);
    text.starts_with(|first: char| first.is_ascii_alphabetic())
        && text.bytes().all(is_allowed)
        && !RESERVED.contains(&text.to_ascii_lowercase().as_str())
}

fn quote(text: &str) -> String {
    let mut quoted = String::with_capacity(text.len() + 2);
    quoted.push('"');
    for letter in text.chars() {
        match letter {
            '"' => quoted += "\\\"",
            '\\' => quoted += "\\\\",
            '\n' => quoted += "\\n",
            '\r' => quoted += "\\r",
            '\t' => quoted += "\\t",
            letter if is_printable(letter) => quoted.push(letter),
            letter => {
                // Écrire dans un texte n'échoue jamais.
                let _ = match u32::from(letter) {
                    code @ ..=0xff => write!(quoted, "\\x{code:02x}"),
                    code => write!(quoted, "\\u{code:04x}"),
                };
            }
        }
    }
    quoted.push('"');
    quoted
}

/// Ce que le YAML accepte tel quel. U+0085, U+2028 et U+2029 y sont des retours à la ligne, et U+FEFF
/// marque le début d'un fichier.
fn is_printable(letter: char) -> bool {
    matches!(letter, ' '..='~' | '\u{a0}'..='\u{fffd}' | '\u{10000}'..)
        && !matches!(letter, '\u{2028}' | '\u{2029}' | '\u{feff}')
}
