//! Les textes de l'outil, dans les deux langues (RG-60).

use std::sync::LazyLock;

use super::domain::reading::Problem;
use crate::core::i18n::{FieldTexts, Language};

#[cfg(test)]
#[path = "texts_test.rs"]
mod texts_test;

const FRENCH_SOURCE: &str = include_str!("locales/fr.toml");
const ENGLISH_SOURCE: &str = include_str!("locales/en.toml");

static FRENCH: LazyLock<Texts> = LazyLock::new(|| built_in(FRENCH_SOURCE));
static ENGLISH: LazyLock<Texts> = LazyLock::new(|| built_in(ENGLISH_SOURCE));

crate::locale_texts! {
/// Un texte absent ou en trop dans un fichier est une erreur. `{mot}` est remplacé à l'affichage.
pub struct Texts {
    /// Celle du fichier : elle donne aussi les textes communs.
    pub language: Language,
    pub name: String,
    pub description: String,
    pub encrypted: String,
    pub clear_text: String,
    pub password: String,
    pub vault_id: String,
    pub ignored_vault_id: String,
    pub ignored_vault_id_help: String,
    pub value_name: String,
    pub file: String,
    pub yaml_value: String,
    pub switch_form: String,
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
    pub typing: String,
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
    pub list: String,
    pub yaml: String,
    pub copy_all: String,
    pub value_title: String,
    pub unnamed: String,
    pub empty_value: String,
    pub no_vault_id: String,
    pub password_of: String,
    pub progress: String,
    pub one_opened: String,
    pub values_opened: String,
    pub one_closed: String,
    pub values_closed: String,
    pub ignored_password: String,
    pub ignored_only_password: String,
    pub folded_values: String,
    pub not_a_value: String,
    pub value_already_a_vault: String,
    pub loading: String,
    pub cache_lost: String,
    pub on_close: String,
    pub on_close_help: String,
    pub ask: String,
    pub keep: String,
    pub discard: String,
    pub keep_password: String,
    pub keep_password_help: String,
    pub encrypt_password: String,
    pub encrypt_password_help: String,
    pub yes: String,
    pub no: String,
    pub update_delay: String,
    pub update_delay_help: String,
    pub no_delay: String,
    pub millisecond: String,
    pub second: String,
    pub max_text: String,
    pub max_text_help: String,
    pub no_limit: String,
}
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

    /// Le nom d'une étiquette de vault ID.
    pub fn label<'a>(&'a self, name: &'a str) -> &'a str {
        if name.is_empty() {
            &self.no_vault_id
        } else {
            name
        }
    }

    pub fn delay(&self, milliseconds: u32) -> String {
        match milliseconds {
            0 => self.no_delay.clone(),
            _ if milliseconds.is_multiple_of(1000) => {
                format!("{} {}", milliseconds / 1000, self.second)
            }
            _ => format!("{milliseconds} {}", self.millisecond),
        }
    }

    /// RG-206
    pub fn opened_values(&self, count: usize, total: usize) -> String {
        // En français, zéro est au singulier. En anglais, il est au pluriel.
        let is_one = count == 1 || (count == 0 && self.language == Language::French);
        let text = if is_one {
            &self.one_opened
        } else {
            &self.values_opened
        };
        text.replace("{count}", &count.to_string())
            .replace("{total}", &total.to_string())
    }

    /// RG-227
    pub fn closed_values(&self, count: usize) -> String {
        if count == 1 {
            self.one_closed.clone()
        } else {
            self.values_closed.replace("{count}", &count.to_string())
        }
    }

    /// Ce qui s'est passé et quoi faire (RG-16).
    pub fn problem(&self, problem: &Problem) -> String {
        match problem {
            Problem::NotAVault => self.not_a_vault.clone(),
            Problem::Several(count) => self.several.replace("{count}", &count.to_string()),
            Problem::NotAValue => self.not_a_value.clone(),
            Problem::Damaged => self.damaged.clone(),
            Problem::UnsupportedVersion(name) => self.unsupported_version.replace("{name}", name),
            Problem::UnsupportedCipher(name) => self.unsupported_cipher.replace("{name}", name),
            Problem::WrongPassword => self.wrong_password.clone(),
        }
    }
}

/// Le fichier fait partie de l'exe et les tests le vérifient : une erreur ici est un bug.
fn built_in(source: &str) -> Texts {
    parse(source).expect("built-in locale file is valid")
}
