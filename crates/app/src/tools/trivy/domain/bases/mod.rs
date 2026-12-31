//! Les deux bases de Trivy, dans `.cache/trivy/` : leur date, leur taille et leurs restes (RG-252 à
//! RG-254, RG-258, RG-286). C'est Trivy qui les télécharge et les lit.

use std::{fs, io, path::PathBuf};

use chrono::{DateTime, TimeDelta, Utc};
use serde::{Deserialize, Serialize};

use super::{files::accepted_file::FileKind, settings::GIGABYTE};

pub mod base_download;

#[cfg(test)]
#[path = "bases_test.rs"]
pub mod bases_test;

const MEGABYTE: u64 = 1024 * 1024;
/// Écrit par Trivy une fois la base entièrement installée. Sans lui, la base est un reste.
const METADATA: &str = "metadata.json";
/// Trivy ne télécharge pas une base prise il y a moins d'une heure, même périmée.
const RECENT: TimeDelta = TimeDelta::hours(1);

/// Le dossier de Trivy : ses bases, et des dossiers vidés après chaque scan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Folders {
    pub cache: PathBuf,
    /// Les téléchargements en cours.
    pub temporary: PathBuf,
    /// La copie du fichier scanné, et la réponse de Trivy.
    pub scan: PathBuf,
    /// RG-260 : le dossier personnel vu par Trivy, toujours vide.
    pub home: PathBuf,
}

impl Folders {
    pub fn new(cache: PathBuf) -> Self {
        Self {
            temporary: cache.join("tmp"),
            scan: cache.join("scan"),
            home: cache.join("home"),
            cache,
        }
    }

    pub fn base(&self, base: Base) -> PathBuf {
        self.cache.join(base.folder())
    }

    pub fn metadata(&self, base: Base) -> PathBuf {
        self.base(base).join(METADATA)
    }

    /// RG-258 : supprime ce qui ne sert qu'à un scan, et une base restée à moitié installée.
    pub fn remove_leftovers(&self) {
        for folder in [&self.temporary, &self.scan, &self.home] {
            // Un fichier retenu par l'antivirus partira au scan suivant, ou au lancement.
            let _ = fs::remove_dir_all(folder);
        }
        for base in Base::ALL {
            if !self.metadata(base).is_file() {
                let _ = fs::remove_dir_all(self.base(base));
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Base {
    Vulnerabilities,
    Java,
}

/// RG-253 : les tailles annoncées, relevées le 2026-12-29. Les bases grossissent avec le temps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sizes {
    pub download: u64,
    pub installed: u64,
    /// Pendant l'installation, le fichier téléchargé et la base existent en même temps.
    pub peak: u64,
}

impl Base {
    pub const ALL: [Self; 2] = [Self::Vulnerabilities, Self::Java];

    /// RG-252 : la base Java ne sert qu'à un `.jar`.
    pub fn needed_for(kind: FileKind) -> &'static [Self] {
        match kind {
            FileKind::Jar => &Self::ALL,
            _ => &[Self::Vulnerabilities],
        }
    }

    fn folder(self) -> &'static str {
        match self {
            Self::Vulnerabilities => "db",
            Self::Java => "java-db",
        }
    }

    pub fn sizes(self) -> Sizes {
        let tenths = |count: u64| (GIGABYTE * count).div_ceil(10);
        match self {
            Self::Vulnerabilities => Sizes {
                download: 149 * MEGABYTE,
                installed: 2 * GIGABYTE,
                peak: tenths(22),
            },
            Self::Java => Sizes {
                download: 976 * MEGABYTE,
                installed: tenths(16),
                peak: tenths(35),
            },
        }
    }
}

/// Une base installée.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Installed {
    pub updated_at: DateTime<Utc>,
    pub next_update: DateTime<Utc>,
    downloaded_at: DateTime<Utc>,
    pub bytes: u64,
}

impl Installed {
    pub fn is_outdated(&self, now: DateTime<Utc>) -> bool {
        now >= self.next_update
    }

    /// La même règle que Trivy : il ne ferait rien dans les autres cas.
    pub fn can_be_updated(&self, now: DateTime<Utc>) -> bool {
        self.is_outdated(now) && now - self.downloaded_at >= RECENT
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Metadata {
    updated_at: DateTime<Utc>,
    next_update: DateTime<Utc>,
    downloaded_at: DateTime<Utc>,
}

/// `None` si la base est absente, ou n'est pas entièrement installée.
pub fn read(folders: &Folders, base: Base) -> Option<Installed> {
    let folder = folders.base(base);
    let text = fs::read_to_string(folders.metadata(base)).ok()?;
    let metadata: Metadata = serde_json::from_str(&text).ok()?;
    // RG-286 : la taille réelle, celle de tous les fichiers du dossier.
    let mut bytes = 0;
    for entry in fs::read_dir(folder).ok()? {
        bytes += entry.ok()?.metadata().ok()?.len();
    }
    Some(Installed {
        updated_at: metadata.updated_at,
        next_update: metadata.next_update,
        downloaded_at: metadata.downloaded_at,
        bytes,
    })
}

/// RG-287 : la base sera téléchargée de nouveau au prochain scan.
pub fn remove(folders: &Folders, base: Base) -> io::Result<()> {
    // En premier : si le reste résiste, la base n'est plus vue comme utilisable.
    fs::remove_file(folders.metadata(base))?;
    fs::remove_dir_all(folders.base(base))
}
