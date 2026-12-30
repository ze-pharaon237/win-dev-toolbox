//! Langues de l'interface (F-20). Les textes sont dans `locales/`, intégrés à l'exe.

use std::sync::LazyLock;

use serde::{Deserialize, Serialize};
use update_protocol::{Failure, Version};

pub use self::{
    field_texts::{FieldTexts, KILOBYTE, MEGABYTE},
    gap_texts::GapTexts,
    locale_file::LocaleFile,
};

mod field_texts;
mod gap_texts;
mod locale_file;

#[cfg(test)]
#[path = "i18n_test.rs"]
mod i18n_test;

const FRENCH_SOURCE: &str = include_str!("../../locales/fr.toml");
const ENGLISH_SOURCE: &str = include_str!("../../locales/en.toml");

// Lus une seule fois, au premier usage.
static FRENCH: LazyLock<Texts> = LazyLock::new(|| built_in(FRENCH_SOURCE));
static ENGLISH: LazyLock<Texts> = LazyLock::new(|| built_in(ENGLISH_SOURCE));

/// Les codes « fr » et « en » sont ceux de `settings.toml`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    #[serde(rename = "fr")]
    French,
    #[default]
    #[serde(rename = "en")]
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
    pub notices: NoticeTexts,
    pub notifications: NotificationTexts,
    pub closing: ClosingTexts,
    pub update_failures: UpdateFailureTexts,
    pub fields: FieldTexts,
    pub gaps: GapTexts,
    pub startup: StartupTexts,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BarTexts {
    pub home: String,
    /// RG-33 : `{name}` est remplacé par le nom de l'outil.
    pub working: String,
    pub unseen: String,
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
    /// Le titre au-dessus des outils, dans le menu.
    pub tools: String,
    pub appearance: String,
    pub theme: String,
    pub theme_help: String,
    pub light: String,
    pub dark: String,
    pub language: String,
    pub language_help: String,
    pub log: String,
    pub log_enabled: String,
    pub log_enabled_help: String,
    pub enabled: String,
    pub disabled: String,
    pub log_level: String,
    pub log_level_help: String,
    pub level_error: String,
    pub level_warning: String,
    pub level_info: String,
    pub level_debug: String,
    pub log_days: String,
    pub log_days_help: String,
    pub days: String,
    pub log_folder: String,
    pub log_folder_help: String,
    pub open_folder: String,
    pub updates: String,
    pub auto_update: String,
    pub auto_update_help: String,
    pub never: String,
    pub at_startup: String,
    pub check_update: String,
    pub check_update_help: String,
    pub check_now: String,
    pub checking: String,
    pub up_to_date: String,
    /// `{version}` est remplacé par le numéro.
    pub available: String,
    pub install: String,
    /// De même.
    pub downloading: String,
    pub about: String,
    pub version: String,
    pub app_folder: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NoticeTexts {
    pub dismiss: String,
    pub folder_read_only: String,
    pub settings_set_aside: String,
    pub settings_stuck: String,
    pub settings_not_saved: String,
    pub folder_not_opened: String,
    pub content_not_saved: String,
    /// `{version}` est remplacé par le numéro.
    pub update_available: String,
    pub update_not_installed: String,
}

/// F-12 : la cloche et le message.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NotificationTexts {
    pub title: String,
    pub one_unread: String,
    pub many_unread: String,
    pub none: String,
    pub unread: String,
    pub see_result: String,
}

/// RG-102 : la question posée avant de fermer.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClosingTexts {
    /// RG-457
    pub save_title: String,
    pub unsaved: String,
    pub save: String,
    pub do_not_save: String,
    pub keep_title: String,
    /// `{tools}` est remplacé par les noms des outils.
    pub tools: String,
    pub remember: String,
    pub keep: String,
    pub discard: String,
    pub close_title: String,
    pub close: String,
    pub cancel: String,
}

/// RG-54 : pourquoi une recherche ou un téléchargement n'a pas abouti.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateFailureTexts {
    pub network: String,
    pub refused: String,
    pub invalid: String,
    pub disk: String,
    pub unavailable: String,
}

impl UpdateFailureTexts {
    pub fn of(&self, failure: Failure) -> &str {
        match failure {
            Failure::Network => &self.network,
            Failure::Refused => &self.refused,
            Failure::Invalid => &self.invalid,
            Failure::Disk => &self.disk,
            Failure::Unavailable => &self.unavailable,
        }
    }
}

/// Place le numéro de version dans un texte.
pub fn with_version(text: &str, version: Version) -> String {
    text.replace("{version}", &version.to_string())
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
