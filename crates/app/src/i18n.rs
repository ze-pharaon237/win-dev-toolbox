//! Langues de l'interface (F-20). Les textes sont dans `locales/`, intégrés à l'exe.

use std::sync::LazyLock;

use serde::Deserialize;

#[cfg(test)]
#[path = "i18n_test.rs"]
mod i18n_test;

const FRENCH_SOURCE: &str = include_str!("../locales/fr.toml");
const ENGLISH_SOURCE: &str = include_str!("../locales/en.toml");

// Lus une seule fois, au premier usage.
static FRENCH: LazyLock<Texts> = LazyLock::new(|| built_in(FRENCH_SOURCE));
static ENGLISH: LazyLock<Texts> = LazyLock::new(|| built_in(ENGLISH_SOURCE));

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    French,
    English,
}

impl Language {
    pub const ALL: [Self; 2] = [Self::French, Self::English];

    /// RG-59 : français si Windows est en français, anglais dans tous les autres cas.
    pub fn from_locale(locale: Option<&str>) -> Self {
        // « fr-FR » ou « fr_CA » : seule la première partie donne la langue.
        let primary = locale.and_then(|name| name.split(['-', '_']).next());
        match primary {
            Some(code) if code.eq_ignore_ascii_case("fr") => Self::French,
            _ => Self::English,
        }
    }

    pub fn texts(self) -> &'static Texts {
        match self {
            Self::French => &FRENCH,
            Self::English => &ENGLISH,
        }
    }
}

/// RG-60 : chaque texte est un champ. Un texte absent ou en trop dans un fichier est une erreur.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Texts {
    /// Nom de la langue, écrit dans cette langue.
    pub language_name: String,
    pub bar: BarTexts,
    pub home: HomeTexts,
    pub settings: SettingsTexts,
    pub startup: StartupTexts,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BarTexts {
    pub home: String,
    pub settings: String,
    pub minimize: String,
    pub maximize: String,
    pub restore: String,
    pub close: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HomeTexts {
    pub title: String,
    pub no_tools: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SettingsTexts {
    pub title: String,
    pub appearance: String,
    pub theme: String,
    pub theme_help: String,
    pub light: String,
    pub dark: String,
    pub language: String,
    pub language_help: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StartupTexts {
    pub display_error: String,
}

fn parse(source: &str) -> Result<Texts, toml::de::Error> {
    toml::from_str(source)
}

/// Le fichier fait partie de l'exe et les tests le vérifient : une erreur ici est un bug.
fn built_in(source: &str) -> Texts {
    parse(source).expect("built-in locale file is valid")
}
