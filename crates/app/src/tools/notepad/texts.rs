//! Les textes de l'outil, dans les deux langues (RG-60).

use std::sync::LazyLock;

use serde::Deserialize;

use super::domain::{
    keeping::Failure,
    note_files::ReadProblem,
    note_format::FormatError,
    style::{Formatting, Highlight, Size, TextColor},
};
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
    pub note: String,
    pub first_note: String,
    pub empty_note: String,
    pub opening: String,
    pub paste_plain: String,
    pub bold: String,
    pub bold_letter: String,
    pub italic: String,
    pub italic_letter: String,
    pub underline: String,
    pub underline_letter: String,
    pub strike: String,
    pub strike_letter: String,
    pub code: String,
    pub size: String,
    pub size_small: String,
    pub size_normal: String,
    pub size_large: String,
    pub size_title: String,
    pub color: String,
    pub choose_color: String,
    pub no_color: String,
    pub highlight: String,
    pub choose_highlight: String,
    pub no_highlight: String,
    pub red: String,
    pub orange: String,
    pub yellow: String,
    pub green: String,
    pub blue: String,
    pub gray: String,
    pub syntax_help: String,
    pub typed: String,
    pub obtained: String,
    pub sample: String,
    pub unchanged: String,
    pub line_start_help: String,
    pub mark_help: String,
    pub undo_help: String,
    pub saved: String,
    pub saving: String,
    pub not_saved: String,
    pub read_only_folder: String,
    pub disk_full: String,
    pub write_failed: String,
    pub file_changed: String,
    pub one_character: String,
    pub characters: String,
    pub changed_outside: String,
    pub keep_mine: String,
    pub keep_mine_help: String,
    pub take_file: String,
    pub take_file_help: String,
    pub not_a_note: String,
    pub newer_note: String,
    pub unreachable_note: String,
    pub closing: String,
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

    pub fn size_name(&self, size: Size) -> &str {
        match size {
            Size::Small => &self.size_small,
            Size::Normal => &self.size_normal,
            Size::Large => &self.size_large,
            Size::Title => &self.size_title,
        }
    }

    pub fn color_name(&self, color: TextColor) -> &str {
        match color {
            TextColor::Red => &self.red,
            TextColor::Orange => &self.orange,
            TextColor::Green => &self.green,
            TextColor::Blue => &self.blue,
            TextColor::Gray => &self.gray,
        }
    }

    pub fn highlight_name(&self, highlight: Highlight) -> &str {
        match highlight {
            Highlight::Yellow => &self.yellow,
            Highlight::Green => &self.green,
            Highlight::Blue => &self.blue,
            Highlight::Red => &self.red,
        }
    }

    pub fn formatting_name(&self, formatting: Formatting) -> String {
        let name = match formatting {
            Formatting::Bold => &self.bold,
            Formatting::Italic => &self.italic,
            Formatting::Underline => &self.underline,
            Formatting::Strike => &self.strike,
            Formatting::Code => &self.code,
            Formatting::Color(_) => &self.color,
            Formatting::Highlight(_) => &self.highlight,
            Formatting::Size(size) => return format!("{} : {}", self.size, self.size_name(size)),
        };
        name.clone()
    }

    fn reason(&self, failure: Failure) -> &str {
        match failure {
            Failure::ReadOnlyFolder => &self.read_only_folder,
            Failure::DiskFull => &self.disk_full,
            Failure::Other => &self.write_failed,
            Failure::ChangedOutside => &self.file_changed,
        }
    }

    /// RG-356 : avec la raison.
    pub fn not_saved(&self, failure: Failure) -> String {
        self.not_saved.replace("{reason}", self.reason(failure))
    }

    /// RG-357
    pub fn closing(&self, failure: Failure) -> String {
        self.closing.replace("{reason}", self.reason(failure))
    }

    pub fn characters(&self, count: usize) -> String {
        // En français, zéro est au singulier. En anglais, il est au pluriel.
        let is_one = count == 1 || (count == 0 && self.language == Language::French);
        let text = if is_one {
            &self.one_character
        } else {
            &self.characters
        };
        text.replace("{count}", &count.to_string())
    }

    /// Ce qui s'est passé et quoi faire (RG-16).
    pub fn read_problem(&self, problem: ReadProblem) -> &str {
        match problem {
            ReadProblem::Format(FormatError::NotANote) => &self.not_a_note,
            ReadProblem::Format(FormatError::Newer) => &self.newer_note,
            ReadProblem::Unreachable => &self.unreachable_note,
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
