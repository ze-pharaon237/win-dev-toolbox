//! Les textes communs aux champs de texte des outils (RG-60), et la taille d'un texte en toutes lettres.

use serde::Deserialize;

#[cfg(test)]
#[path = "field_texts_test.rs"]
mod field_texts_test;

pub const KILOBYTE: usize = 1024;
pub const MEGABYTE: usize = 1024 * KILOBYTE;
pub const GIGABYTE: usize = 1024 * MEGABYTE;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FieldTexts {
    pub copy: String,
    pub cut: String,
    pub paste: String,
    pub select_all: String,
    pub replace: String,
    pub locked: String,
    pub unlocked: String,
    /// `{size}` est remplacé par une taille.
    pub large: String,
    pub large_formatted: String,
    pub bytes: String,
    pub kilobytes: String,
    pub megabytes: String,
    pub gigabytes: String,
    pub decimal_mark: String,
}

impl FieldTexts {
    /// Une décimale au plus, et seulement pour les Mo et les Go.
    pub fn size(&self, bytes: usize) -> String {
        if bytes < KILOBYTE {
            return format!("{bytes} {}", self.bytes);
        }
        if bytes < MEGABYTE {
            return format!("{} {}", bytes / KILOBYTE, self.kilobytes);
        }
        let (unit, name) = if bytes < GIGABYTE {
            (MEGABYTE, &self.megabytes)
        } else {
            (GIGABYTE, &self.gigabytes)
        };
        let tenths = bytes / (unit / 10);
        let mut number = (tenths / 10).to_string();
        if !tenths.is_multiple_of(10) {
            number += &format!("{}{}", self.decimal_mark, tenths % 10);
        }
        format!("{number} {name}")
    }
}
