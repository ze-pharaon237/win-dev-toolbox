//! Langues de l'interface (F-20). Les textes sont dans `locales/`, intégrés à l'exe.

use std::sync::LazyLock;

use serde::{Deserialize, Serialize};
use update_protocol::{Failure, Version};

pub use self::{
    color_texts::{ColorText, ColorTexts},
    common_texts::CommonTexts,
    data_texts::DataTexts,
    field_texts::{FieldTexts, KILOBYTE, MEGABYTE},
    gap_texts::GapTexts,
    locale_file::LocaleFile,
};

mod color_texts;
mod common_texts;
mod data_texts;
mod field_texts;
mod gap_texts;
mod locale_file;

#[cfg(test)]
#[path = "i18n_test.rs"]
mod i18n_test;

const FRENCH_SOURCE: &str = include_str!("../../../locales/fr.toml");
const ENGLISH_SOURCE: &str = include_str!("../../../locales/en.toml");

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
    pub common: CommonTexts,
    pub bar: BarTexts,
    pub home: HomeTexts,
    pub settings: SettingsTexts,
    pub data: DataTexts,
    pub themes: ThemeTexts,
    /// RG-602 : les couleurs réglées dans Apparence.
    pub theme_colors: ColorTexts,
    pub notices: NoticeTexts,
    pub notifications: NotificationTexts,
    pub memory: MemoryTexts,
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
}

/// RG-620 à RG-623
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MemoryTexts {
    pub title: String,
    /// Au survol du bouton.
    pub help: String,
    pub clear: String,
    pub clear_all: String,
    /// Pour un lecteur d'écran. `{tool}` et `{name}` sont remplacés par l'outil et la donnée.
    pub clear_one: String,
    pub none: String,
    /// La même donnée dans plusieurs outils.
    pub undo_history: String,
    pub undo_history_loss: String,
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
    /// RG-705 : l'onglet d'une rubrique qui ne nomme pas les siens, puis celui des couleurs (RG-707).
    pub general_tab: String,
    pub colors_tab: String,
    pub appearance: String,
    pub theme: String,
    pub theme_help: String,
    pub light: String,
    pub dark: String,
    /// RG-594
    pub dark_2: String,
    pub language: String,
    pub language_help: String,
    /// RG-693
    pub zoom: String,
    pub zoom_help: String,
    pub zoom_in: String,
    pub zoom_out: String,
    pub log: String,
    pub log_enabled: String,
    pub log_enabled_help: String,
    pub log_level: String,
    pub log_level_help: String,
    pub level_error: String,
    pub level_warning: String,
    pub level_info: String,
    pub level_debug: String,
    pub log_days: String,
    pub log_days_help: String,
    pub day: String,
    pub days: String,
    pub log_folder: String,
    pub log_folder_help: String,
    pub open_folder: String,
    pub updates: String,
    pub auto_update: String,
    pub auto_update_help: String,
    /// RG-748
    pub update_interval: String,
    pub update_interval_help: String,
    pub only_at_startup: String,
    pub every_hour: String,
    pub every_six_hours: String,
    pub every_day: String,
    /// RG-749
    pub on_update: String,
    pub on_update_help: String,
    pub only_tell: String,
    pub download_first: String,
    pub check_update_help: String,
    pub check_now: String,
    pub checking: String,
    pub up_to_date: String,
    /// `{version}` est remplacé par le numéro.
    pub available: String,
    /// RG-750
    pub download_and_install: String,
    pub install: String,
    /// De même.
    pub downloading: String,
    pub ready: String,
    /// RG-752 : `{date}` est remplacé par un jour et son heure.
    pub last_check: String,
    pub about: String,
    pub application: String,
    pub version: String,
    pub app_folder: String,
    pub open: String,
    pub settings_file: String,
    pub data: String,
    /// RG-753
    pub reset_block: String,
    pub reset: String,
    pub reset_help: String,
    pub reset_button: String,
    pub reset_title: String,
    pub reset_text: String,
    pub reset_kept: String,
    pub reset_action: String,
}

/// Les thèmes personnalisés (evol-0009).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThemeTexts {
    pub create_title: String,
    pub create_help: String,
    pub create: String,
    pub name: String,
    pub name_needed: String,
    pub name_taken: String,
    pub import: String,
    pub import_title: String,
    pub import_help: String,
    pub import_action: String,
    /// `{reason}` est remplacé par un des textes de `import_problems`.
    pub not_imported: String,
    pub import_problems: ImportProblemTexts,
    pub rename_title: String,
    pub rename_help: String,
    pub delete_title: String,
    /// `{name}` est remplacé par le nom du thème.
    pub delete_text: String,
    pub delete_active: String,
    pub not_deleted: String,
    pub export: String,
    /// `{name}` est remplacé par le nom du fichier.
    pub exported: String,
    pub not_exported: String,
    pub export_disabled: String,
    pub reload: String,
    pub reload_help: String,
    /// `{files}` est remplacé par les noms des fichiers.
    pub unreadable: String,
    /// Pour un lecteur d'écran.
    pub options: String,
    /// Le nom de la liste de fichiers, dans la fenêtre de Windows.
    pub file_type: String,
    /// RG-611
    pub read_only: String,
    /// `{name}` est remplacé par le nom du thème.
    pub colors_of: String,
    /// RG-741 : les titres des groupes de couleurs.
    pub surfaces_block: String,
    pub texts_block: String,
    pub messages_block: String,
    pub syntax_block: String,
    pub in_tools: String,
    pub history: String,
    /// Pour un lecteur d'écran. `{name}` est remplacé par le nom de la couleur.
    pub history_of: String,
    pub no_history: String,
    /// RG-607 : `{backgrounds}` est remplacé par les noms des fonds.
    pub hard_to_read: String,
}

/// RG-613 : pourquoi un fichier est refusé. `{line}`, `{found}`, `{current}` et `{key}` sont remplacés.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImportProblemTexts {
    pub unreadable: String,
    pub too_big: String,
    pub not_toml: String,
    pub obsolete: String,
    pub too_recent: String,
    pub wrong_value: String,
    pub wrong_color: String,
    pub unknown_key: String,
    pub missing: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NoticeTexts {
    pub folder_read_only: String,
    pub settings_set_aside: String,
    pub settings_stuck: String,
    pub settings_not_saved: String,
    pub folder_not_opened: String,
    pub content_not_saved: String,
    /// RG-610
    pub theme_missing: String,
    /// `{version}` est remplacé par le numéro.
    pub update_available: String,
    /// De même. RG-750
    pub update_ready: String,
    pub update_not_installed: String,
    /// RG-775
    pub restored: String,
    pub put_back: String,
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
    pub unsaved: String,
    pub keep_title: String,
    /// `{tools}` est remplacé par les noms des outils.
    pub tools: String,
    pub remember: String,
    pub close_title: String,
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
    /// RG-775
    pub restore_stuck: String,
}

fn parse(source: &str) -> Result<Texts, toml::de::Error> {
    toml::from_str(source)
}

/// Le fichier fait partie de l'exe et les tests le vérifient : une erreur ici est un bug.
fn built_in(source: &str) -> Texts {
    parse(source).expect("built-in locale file is valid")
}
