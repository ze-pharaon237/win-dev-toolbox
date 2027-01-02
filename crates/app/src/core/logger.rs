//! Le journal, un fichier par jour dans `logs/` (F-14). RG-61 : toujours en anglais.
//! RG-43 : seuls les événements de la liste `Event` peuvent y entrer, jamais un texte libre.

use std::{
    fmt,
    fs::{self, OpenOptions},
    io::{self, Write as _},
    panic::{self, Location},
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicI32, AtomicU8, AtomicU16, Ordering},
    },
    time::Duration,
};

use chrono::{Datelike as _, Local, NaiveDate, NaiveDateTime};
use update_protocol::{Failure, Version};

use crate::{
    core::{
        backup_file,
        settings::{LogLevel, Settings},
    },
    system::folder::{AppFolder, LOGS},
};

#[cfg(test)]
#[path = "logger_test.rs"]
mod logger_test;

const FILE_NAME: &str = "%Y-%m-%d.log";

/// Tout ce que le journal sait noter. Aucun champ n'accepte un texte ou un chemin (RG-15, RG-43).
pub enum Event<'a> {
    Started,
    Stopped,
    DisplayFailed,
    /// RG-44 : l'endroit du code, sans le message.
    Crashed(&'a Location<'a>),
    SettingsSetAside,
    SettingsStuck,
    SettingsNotSaved(io::ErrorKind),
    FolderNotOpened(io::ErrorKind),
    SettingsSaved,
    OldLogsDeleted(usize),
    CalledBySecondLaunch,
    UpToDate,
    UpdateFound(Version),
    UpdateDownloaded(Version),
    UpdateSearchFailed(Failure),
    InstallingUpdate(Version),
    /// RG-52 : l'ancienne version a été remise en place.
    UpdateRolledBack,
    /// F-101
    BackedUp,
    BackupFailed(backup_file::Failure),
    /// F-102 : préparée, puis terminée au lancement suivant (RG-775).
    RestoreReady,
    RestoreFailed(backup_file::Failure),
    Restored,
    PreviousDataPutBack,
    NotRestarted(io::ErrorKind),
    /// RG-135 : un contenu à garder n'a pas pu être enregistré ou supprimé.
    ContentNotSaved {
        tool: &'static str,
    },
    /// RG-124 : un contenu gardé était illisible.
    ContentSetAside {
        tool: &'static str,
    },
    /// RG-359 : un contenu gardé est illisible, et son fichier reste tel quel.
    ContentUnreadable {
        tool: &'static str,
    },
    /// RG-43 : le nom de l'outil est écrit dans le code, jamais saisi.
    Task {
        tool: &'static str,
        end: TaskEnd,
        elapsed: Duration,
    },
}

/// RG-11 : les trois façons de finir, pour un traitement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaskEnd {
    Done,
    Cancelled,
    Failed,
}

impl Event<'_> {
    /// RG-66. Un nouvel événement oblige à choisir son niveau.
    fn level(&self) -> LogLevel {
        match self {
            Self::DisplayFailed
            | Self::Crashed(_)
            | Self::SettingsStuck
            | Self::SettingsNotSaved(_)
            | Self::FolderNotOpened(_)
            | Self::UpdateRolledBack
            | Self::BackupFailed(_)
            | Self::RestoreFailed(_)
            | Self::PreviousDataPutBack
            | Self::NotRestarted(_)
            | Self::ContentNotSaved { .. }
            | Self::Task {
                end: TaskEnd::Failed,
                ..
            } => LogLevel::Error,
            Self::SettingsSetAside
            | Self::ContentSetAside { .. }
            | Self::ContentUnreadable { .. }
            | Self::UpdateSearchFailed(_) => LogLevel::Warning,
            Self::Started
            | Self::Stopped
            | Self::UpdateFound(_)
            | Self::UpdateDownloaded(_)
            | Self::InstallingUpdate(_)
            | Self::BackedUp
            | Self::RestoreReady
            | Self::Restored
            | Self::Task { .. } => LogLevel::Info,
            Self::SettingsSaved
            | Self::OldLogsDeleted(_)
            | Self::CalledBySecondLaunch
            | Self::UpToDate => LogLevel::Debug,
        }
    }
}

impl fmt::Display for Event<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Started => write!(f, "started version={}", env!("CARGO_PKG_VERSION")),
            Self::Stopped => write!(f, "stopped"),
            Self::DisplayFailed => write!(f, "display could not start"),
            Self::Crashed(place) => write!(f, "crashed at {}:{}", place.file(), place.line()),
            Self::SettingsSetAside => write!(f, "settings unreadable, set aside"),
            Self::SettingsStuck => write!(f, "settings unreadable, could not be set aside"),
            Self::SettingsNotSaved(kind) => write!(f, "settings not saved: {kind:?}"),
            Self::FolderNotOpened(kind) => write!(f, "folder not opened: {kind:?}"),
            Self::SettingsSaved => write!(f, "settings saved"),
            Self::OldLogsDeleted(count) => write!(f, "old logs deleted: {count}"),
            Self::CalledBySecondLaunch => write!(f, "window called by a second launch"),
            Self::UpToDate => write!(f, "no newer version"),
            Self::UpdateFound(version) => write!(f, "newer version found: {version}"),
            Self::UpdateDownloaded(version) => write!(f, "version {version} downloaded"),
            Self::UpdateSearchFailed(failure) => write!(f, "update failed: {failure}"),
            Self::InstallingUpdate(version) => write!(f, "installing version {version}"),
            Self::UpdateRolledBack => write!(f, "update not installed, previous version restored"),
            Self::BackedUp => write!(f, "data backed up"),
            Self::BackupFailed(failure) => write!(f, "backup failed: {failure:?}"),
            Self::RestoreReady => write!(f, "restore ready, restarting"),
            Self::RestoreFailed(failure) => write!(f, "restore failed: {failure:?}"),
            Self::Restored => write!(f, "backup restored"),
            Self::PreviousDataPutBack => write!(f, "restore failed, previous data put back"),
            Self::NotRestarted(kind) => write!(f, "app not restarted: {kind:?}"),
            Self::ContentNotSaved { tool } => write!(f, "content not saved tool={tool}"),
            Self::ContentSetAside { tool } => {
                write!(f, "content unreadable, set aside tool={tool}")
            }
            Self::ContentUnreadable { tool } => write!(f, "content unreadable tool={tool}"),
            Self::Task { tool, end, elapsed } => {
                let end = match end {
                    TaskEnd::Done => "done",
                    TaskEnd::Cancelled => "cancelled",
                    TaskEnd::Failed => "failed",
                };
                write!(f, "task {end} tool={tool} ms={}", elapsed.as_millis())
            }
        }
    }
}

fn level_name(level: LogLevel) -> &'static str {
    match level {
        LogLevel::Error => "ERROR",
        LogLevel::Warning => "WARN",
        LogLevel::Info => "INFO",
        LogLevel::Debug => "DEBUG",
    }
}

/// L'heure locale, remplaçable pour tester « minuit » sans attendre.
type Clock = Box<dyn Fn() -> NaiveDateTime + Send + Sync>;

/// Sans verrou : un plantage peut survenir n'importe où, même pendant une écriture.
pub struct Logger {
    /// RG-41 : vide si le dossier n'est pas modifiable, rien n'est alors noté.
    logs: Option<PathBuf>,
    enabled: AtomicBool,
    /// Le niveau choisi, sous forme de nombre : 0 pour les erreurs, 3 pour le débogage.
    max_level: AtomicU8,
    keep_days: AtomicU16,
    /// Jour de la dernière écriture, pour voir passer minuit.
    last_day: AtomicI32,
    clock: Clock,
}

impl Logger {
    pub fn new(folder: &AppFolder, settings: &Settings) -> Self {
        let clock = Box::new(|| Local::now().naive_local());
        Self::with_clock(folder, settings, clock)
    }

    fn with_clock(folder: &AppFolder, settings: &Settings, clock: Clock) -> Self {
        let logger = Self {
            logs: folder.writable_root().map(|root| root.join(LOGS)),
            enabled: AtomicBool::default(),
            max_level: AtomicU8::default(),
            keep_days: AtomicU16::default(),
            last_day: AtomicI32::new(clock().num_days_from_ce()),
            clock,
        };
        logger.configure(settings);
        logger
    }

    /// RG-36 : s'applique tout de suite.
    pub fn configure(&self, settings: &Settings) {
        self.enabled.store(settings.log_enabled, Ordering::Relaxed);
        self.max_level
            .store(settings.log_level as u8, Ordering::Relaxed);
        self.keep_days
            .store(settings.log_days.get(), Ordering::Relaxed);
    }

    /// RG-65, RG-66 : vrai si le journal est activé et si ce niveau est demandé.
    fn accepts(&self, level: LogLevel) -> bool {
        self.enabled.load(Ordering::Relaxed)
            && level as u8 <= self.max_level.load(Ordering::Relaxed)
    }

    pub fn write(&self, event: Event<'_>) {
        let Some(logs) = &self.logs else { return };
        let now = (self.clock)();
        let level = event.level();
        if self.accepts(level) {
            let time = now.format("%H:%M:%S");
            let line = format!("{time} {:<5} {event}\n", level_name(level));
            // Le journal ne peut pas annoncer sa propre panne : l'appli continue sans lui.
            let _ = append(logs, &now.format(FILE_NAME).to_string(), &line);
        }

        // RG-42 : à minuit, un fichier de plus est peut-être trop vieux, journal activé ou non.
        let today = now.num_days_from_ce();
        if self.last_day.swap(today, Ordering::Relaxed) != today {
            self.clean();
        }
    }

    /// RG-42 : supprime les journaux trop vieux, et seulement des journaux.
    pub fn clean(&self) {
        let Some(logs) = &self.logs else { return };
        let Ok(entries) = fs::read_dir(logs) else {
            return;
        };
        let today = (self.clock)().date();
        let keep_days = i64::from(self.keep_days.load(Ordering::Relaxed));
        let mut deleted = 0;
        for entry in entries.flatten() {
            let day = entry.file_name().to_str().and_then(day_of);
            if day.is_some_and(|day| (today - day).num_days() > keep_days) {
                // Un fichier ouvert ailleurs sera supprimé une prochaine fois.
                deleted += usize::from(fs::remove_file(entry.path()).is_ok());
            }
        }
        if deleted > 0 {
            self.write(Event::OldLogsDeleted(deleted));
        }
    }
}

fn append(logs: &Path, name: &str, line: &str) -> io::Result<()> {
    fs::create_dir_all(logs)?;
    let path = logs.join(name);
    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    file.write_all(line.as_bytes())
}

/// Le jour d'un fichier du journal. `None` pour tout autre fichier.
fn day_of(name: &str) -> Option<NaiveDate> {
    let day = NaiveDate::parse_from_str(name, FILE_NAME).ok()?;
    // La lecture accepte aussi « 2026-1-5.log », que l'appli n'écrit jamais.
    (day.format(FILE_NAME).to_string() == name).then_some(day)
}

/// RG-44 : note chaque plantage. Le message d'origine peut citer le texte traité : il n'est
/// affiché que dans le terminal, en débogage.
pub fn log_crashes(logger: &Arc<Logger>) {
    let logger = Arc::clone(logger);
    let default_hook = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        if let Some(place) = info.location() {
            logger.write(Event::Crashed(place));
        }
        if cfg!(debug_assertions) {
            default_hook(info);
        }
    }));
}
