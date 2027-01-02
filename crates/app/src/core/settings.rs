//! Les réglages, lus et enregistrés dans `settings.toml` (RG-36, RG-37). Sans affichage.

use std::{
    fs, io,
    num::NonZeroU16,
    path::{Path, PathBuf},
    time::Duration,
};

use chrono::{NaiveDate, NaiveDateTime, NaiveTime, Timelike as _};
use serde::{Deserialize, Deserializer, Serialize};

use crate::{
    core::{
        i18n::Language,
        themes::NativeTheme,
        window_place::{self, WindowPlace},
        zoom,
    },
    system::{
        folder::{AppFolder, CACHE, SETTINGS_FILE},
        safe_file,
    },
};

#[cfg(test)]
#[path = "settings_test.rs"]
mod settings_test;

/// RG-42 : 14 jours par défaut. Zéro est impossible : le journal du jour serait supprimé.
const DEFAULT_LOG_DAYS: NonZeroU16 = NonZeroU16::new(14).expect("not zero");

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeChoice {
    Light,
    Dark,
}

/// Un thème natif qui n'est ni Clair ni Sombre (RG-594).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum ThemeVariant {
    #[serde(rename = "dark-2")]
    Dark2,
}

/// Une version plus récente peut en avoir d'autres : le thème de base est alors affiché.
fn known_variant<'de, D: Deserializer<'de>>(source: D) -> Result<Option<ThemeVariant>, D::Error> {
    let name = String::deserialize(source)?;
    Ok((name == "dark-2").then_some(ThemeVariant::Dark2))
}

/// RG-66 : du plus grave au plus détaillé. Chaque niveau comprend ceux qui le précèdent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LogLevel {
    Error,
    Warning,
    Info,
    Debug,
}

/// RG-748 : quand chercher une mise à jour, en plus de chaque démarrage.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UpdateInterval {
    OnlyAtStartup,
    Hour,
    SixHours,
    #[default]
    Day,
}

impl UpdateInterval {
    pub const ALL: [Self; 4] = [Self::OnlyAtStartup, Self::Hour, Self::SixHours, Self::Day];

    pub fn duration(self) -> Option<Duration> {
        let hours = match self {
            Self::OnlyAtStartup => return None,
            Self::Hour => 1,
            Self::SixHours => 6,
            Self::Day => 24,
        };
        Some(Duration::from_secs(hours * 3600))
    }
}

/// RG-749 : ce que fait l'appli d'une nouvelle version. L'installation attend toujours un clic.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OnUpdate {
    #[default]
    Tell,
    Download,
}

/// Un réglage absent du fichier prend sa valeur par défaut. Un réglage inconnu est ignoré (ADR 0008).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// RG-38 : vide tant que je n'ai pas choisi, c'est alors celui de Windows.
    pub theme: Option<ThemeChoice>,
    /// RG-594 : précise `theme`, qui reste celui qu'une version plus ancienne de l'appli affiche.
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "known_variant"
    )]
    pub theme_variant: Option<ThemeVariant>,
    /// RG-598 : le thème personnalisé actif, par le nom de son fichier. `theme` est alors sa base : une
    /// version plus ancienne de l'appli s'en sert.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_theme: Option<String>,
    /// RG-59 : même principe.
    pub language: Option<Language>,
    /// RG-65 : désactivé, plus rien n'est noté.
    pub log_enabled: bool,
    pub log_level: LogLevel,
    pub log_days: NonZeroU16,
    /// RG-748 : recherche une mise à jour sans qu'on le demande.
    pub auto_update: bool,
    /// RG-752 : la dernière recherche. L'heure est à part : une version plus ancienne de l'appli ne sait lire
    /// qu'un jour.
    pub last_update_check: Option<NaiveDate>,
    pub last_update_time: Option<NaiveTime>,
    pub update_interval: UpdateInterval,
    pub on_update: OnUpdate,
    /// RG-694 : celui de toute l'appli, en pour cent.
    #[serde(deserialize_with = "zoom::read_app")]
    pub zoom: u16,
    /// RG-486 : vide avant la première fermeture.
    #[serde(deserialize_with = "window_place::read_or_forget")]
    pub window: Option<WindowPlace>,
    /// ADR 0014 : une section par outil, `[tools.jwt]`. Seul l'outil sait la lire. En dernier : le
    /// format TOML veut les sections après les valeurs simples.
    #[serde(skip_serializing_if = "toml::Table::is_empty")]
    pub tools: toml::Table,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: None,
            theme_variant: None,
            custom_theme: None,
            language: None,
            log_enabled: true,
            log_level: LogLevel::Info,
            log_days: DEFAULT_LOG_DAYS,
            auto_update: false,
            last_update_check: None,
            last_update_time: None,
            update_interval: UpdateInterval::default(),
            on_update: OnUpdate::default(),
            zoom: zoom::PLAIN,
            window: None,
            tools: toml::Table::new(),
        }
    }
}

impl Settings {
    /// Le thème natif choisi. `None` : celui de Windows. Un thème personnalisé passe avant.
    pub fn native_theme(&self) -> Option<NativeTheme> {
        let base = self.theme?;
        Some(match (base, self.theme_variant) {
            (ThemeChoice::Dark, Some(ThemeVariant::Dark2)) => NativeTheme::Dark2,
            _ => base.into(),
        })
    }

    pub fn choose_native_theme(&mut self, theme: NativeTheme) {
        self.theme = Some(theme.base());
        self.theme_variant = (theme == NativeTheme::Dark2).then_some(ThemeVariant::Dark2);
        self.custom_theme = None;
    }

    pub fn choose_custom_theme(&mut self, id: String, base: ThemeChoice) {
        self.theme = Some(base);
        self.theme_variant = None;
        self.custom_theme = Some(id);
    }

    /// RG-752
    pub fn note_update_check(&mut self, now: NaiveDateTime) {
        self.last_update_check = Some(now.date());
        // À la seconde : `settings.toml` se lit aussi à la main.
        self.last_update_time = now.time().with_nanosecond(0);
    }

    /// RG-753, RG-754 : les valeurs de départ, sauf ce qui n'est pas un choix, et ce qui ferait supprimer des
    /// journaux. Chaque outil s'occupe de sa section.
    pub fn reset(&mut self) {
        let start = Self::default();
        *self = Self {
            log_days: self.log_days.max(start.log_days),
            last_update_check: self.last_update_check,
            last_update_time: self.last_update_time,
            window: self.window,
            tools: std::mem::take(&mut self.tools),
            ..start
        };
    }

    /// RG-610
    pub fn follow_windows_theme(&mut self) {
        self.theme = None;
        self.theme_variant = None;
        self.custom_theme = None;
    }
}

/// RG-37 : ce qui n'allait pas dans le fichier de réglages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoadProblem {
    /// Illisible, et renommé pour ne pas être écrasé.
    SetAside,
    /// Illisible, et impossible à renommer : rien ne sera enregistré.
    Stuck,
}

/// Où enregistrer les réglages.
#[derive(Debug, PartialEq, Eq)]
enum Target {
    Folder(PathBuf),
    /// RG-41 : dossier non modifiable, déjà annoncé à l'ouverture.
    Nowhere,
    /// RG-37 : un fichier illisible est resté en place, il ne faut pas l'écraser.
    Blocked,
}

pub struct SettingsStore {
    pub values: Settings,
    target: Target,
}

impl SettingsStore {
    /// N'échoue jamais : sans fichier utilisable, les valeurs par défaut s'appliquent.
    pub fn load(folder: &AppFolder) -> (Self, Option<LoadProblem>) {
        let mut target = match folder.writable_root() {
            Some(root) => Target::Folder(root.to_owned()),
            None => Target::Nowhere,
        };
        let (values, problem) = match folder.root().map(read) {
            None | Some(Ok(None)) => (Settings::default(), None),
            Some(Ok(Some(values))) => (values, None),
            Some(Err(Unreadable)) => (Settings::default(), Some(set_aside(&mut target))),
        };
        (Self { values, target }, problem)
    }

    /// RG-37 : la section d'un outil est illisible. Le fichier est mis de côté, et les autres
    /// réglages restent.
    pub fn set_aside(&mut self) -> LoadProblem {
        set_aside(&mut self.target)
    }

    /// Une coupure ne laisse pas un fichier à moitié écrit.
    pub fn save(&self) -> io::Result<()> {
        let root = match &self.target {
            Target::Folder(root) => root,
            Target::Nowhere => return Ok(()),
            Target::Blocked => return Err(io::ErrorKind::PermissionDenied.into()),
        };
        let text = toml::to_string(&self.values).map_err(io::Error::other)?;
        let temporary = root.join(CACHE).join(SETTINGS_FILE);
        safe_file::replace(&temporary, &root.join(SETTINGS_FILE), text.as_bytes())
    }
}

/// Renomme le fichier. S'il résiste, plus rien ne sera enregistré : il ne faut pas l'écraser.
fn set_aside(target: &mut Target) -> LoadProblem {
    let Target::Folder(root) = target else {
        return LoadProblem::Stuck;
    };
    if fs::rename(root.join(SETTINGS_FILE), free_name(root)).is_ok() {
        return LoadProblem::SetAside;
    }
    *target = Target::Blocked;
    LoadProblem::Stuck
}

/// L'erreur d'origine n'est pas gardée : elle peut citer le contenu du fichier (RG-15).
struct Unreadable;

/// Rend `None` si le fichier n'existe pas, ce qui est normal au premier lancement.
fn read(root: &Path) -> Result<Option<Settings>, Unreadable> {
    let text = match fs::read_to_string(root.join(SETTINGS_FILE)) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(Unreadable),
    };
    toml::from_str(&text).map(Some).map_err(|_| Unreadable)
}

/// RG-37 : un nom libre, pour ne pas écraser un fichier déjà mis de côté.
fn free_name(root: &Path) -> PathBuf {
    let mut path = root.join("settings.invalid.toml");
    let mut number = 2;
    while path.exists() {
        path = root.join(format!("settings.invalid-{number}.toml"));
        number += 1;
    }
    path
}
