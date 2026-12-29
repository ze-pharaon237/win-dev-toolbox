//! Les textes de l'outil, dans les deux langues (RG-60).

use std::sync::LazyLock;

use serde::Deserialize;

use super::domain::reading::Problem;
use crate::core::i18n::{FieldTexts, Language};

#[cfg(test)]
#[path = "texts_test.rs"]
mod texts_test;

const FRENCH_SOURCE: &str = include_str!("locales/fr.toml");
const ENGLISH_SOURCE: &str = include_str!("locales/en.toml");

static FRENCH: LazyLock<Texts> = LazyLock::new(|| built_in(FRENCH_SOURCE));
static ENGLISH: LazyLock<Texts> = LazyLock::new(|| built_in(ENGLISH_SOURCE));

/// Un texte absent ou en trop dans un fichier est une erreur. `{mot}` est remplacé à l'affichage.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Texts {
    /// Celle du fichier : elle donne aussi les textes communs.
    pub language: Language,
    pub name: String,
    pub description: String,
    pub encrypted: String,
    pub clear_text: String,
    pub password: String,
    pub vault_id: String,
    pub value_name: String,
    pub file: String,
    pub yaml_value: String,
    pub show_password: String,
    pub hide_password: String,
    pub erase: String,
    pub cancel: String,
    pub retry: String,
    pub move_to_encrypted: String,
    pub empty_page: String,
    pub missing_password: String,
    pub opened: String,
    pub encrypted_state: String,
    pub new_password: String,
    pub out_of_date: String,
    pub failed: String,
    pub computing: String,
    pub cancelled: String,
    pub crashed: String,
    pub not_a_vault: String,
    pub several: String,
    pub damaged: String,
    pub unsupported_version: String,
    pub unsupported_cipher: String,
    pub wrong_password: String,
    pub folded: String,
    pub binary: String,
    pub outer_space: String,
    pub too_long: String,
    pub already_a_vault: String,
    pub forbidden_name: String,
    pub forbidden_label: String,
    pub final_line_break: String,
    pub crlf: String,
    pub unsaved: String,
    pub ordinary_copy: String,
}

impl Texts {
    pub fn of(language: Language) -> &'static Self {
        match language {
            Language::French => &FRENCH,
            Language::English => &ENGLISH,
        }
    }

    /// Les textes communs à tous les champs, dans la même langue.
    pub fn fields(&self) -> &'static FieldTexts {
        &self.language.texts().fields
    }

    /// Ce qui s'est passé et quoi faire (RG-16).
    pub fn problem(&self, problem: &Problem) -> String {
        match problem {
            Problem::NotAVault => self.not_a_vault.clone(),
            Problem::Several(count) => self.several.replace("{count}", &count.to_string()),
            Problem::Damaged => self.damaged.clone(),
            Problem::UnsupportedVersion(name) => self.unsupported_version.replace("{name}", name),
            Problem::UnsupportedCipher(name) => self.unsupported_cipher.replace("{name}", name),
            Problem::WrongPassword => self.wrong_password.clone(),
        }
    }
}

fn parse(source: &str) -> Result<Texts, toml::de::Error> {
    toml::from_str(source)
}

/// Le fichier fait partie de l'exe et les tests le vérifient : une erreur ici est un bug.
fn built_in(source: &str) -> Texts {
    parse(source).expect("built-in locale file is valid")
}
