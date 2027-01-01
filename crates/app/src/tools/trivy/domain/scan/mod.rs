//! Le déroulé d'un scan : copier, préparer les bases, analyser, puis tout ranger (F-50, F-52).
//! Lancé dans le thread de l'outil : jamais deux scans en même temps (RG-249).

use std::{
    fs::File,
    io,
    path::{Path, PathBuf},
    sync::Arc,
    time::Instant,
};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::{
    bases::{self, Base, Folders},
    disk_space::{self, Shortage},
    files::{
        accepted_file::FileKind,
        scan_copy::{CopyError, Sources},
        skipped_part,
    },
    results::{
        report::{self, Report},
        version::Ecosystem,
    },
    settings::BaseUpdates,
};
use crate::core::{
    logger::{Event, Logger, TaskEnd},
    worker::{Cancel, Cancelled},
};
use {
    command::Step,
    progress::{Progress, Stage},
    running::Ended,
};

pub mod command;
pub mod job;
pub mod progress;
pub mod running;
pub mod series;
pub mod series_summary;
pub mod trivy_output;

#[cfg(test)]
#[path = "scan_test.rs"]
mod scan_test;

/// RG-291 : rend la place libre du disque. Remplacée dans les tests.
pub type FreeSpace = dyn Fn(&Path) -> Option<u64> + Send + Sync;

/// Ce qui ne change pas d'un scan à l'autre.
pub struct Scanner {
    /// `trivy.exe`, à côté de l'appli.
    pub program: PathBuf,
    pub folders: Folders,
    pub free_space: Arc<FreeSpace>,
    pub logger: Arc<Logger>,
    /// Son nom dans le journal.
    pub tool: &'static str,
}

pub struct Request {
    pub file: PathBuf,
    /// RG-266 : c'est la copie gardée, scannée à sa place.
    pub is_kept: bool,
    pub kind: FileKind,
    /// RG-285 : j'ai accepté que Trivy contacte les dépôts Maven.
    pub uses_maven: bool,
    /// Les bibliothèques de développement ou de test, selon les réglages (RG-290, RG-298, RG-638).
    pub dev_dependencies: bool,
    pub base_updates: BaseUpdates,
    /// RG-291 : ce qui doit rester libre, en octets.
    pub preserved_space: u64,
    pub progress: Arc<Progress>,
}

/// RG-254 : le scan a utilisé une base périmée.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OldBase {
    pub base: Base,
    pub updated_at: DateTime<Utc>,
    /// Faux si le réglage est « Manuelle » (RG-290).
    pub has_failed: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Success {
    pub report: Report,
    pub old_bases: Vec<OldBase>,
}

/// Un scan réussi, encore dans les fichiers temporaires.
pub struct Staged<'a> {
    /// Absente si la copie était déjà gardée.
    pub copy: Option<StagedCopy<'a>>,
    /// La réponse de Trivy.
    pub report: &'a Path,
    pub success: &'a Success,
}

pub struct StagedCopy<'a> {
    pub folder: &'a Path,
    /// Celle du fichier choisi, dans ce dossier.
    pub place: &'a Path,
    pub bytes: u64,
}

/// RG-288 : range un scan réussi, avant que ses fichiers temporaires disparaissent.
pub type Keep<'a> = dyn FnMut(&Staged<'_>) -> io::Result<()> + 'a;

/// RG-304 : les téléchargements ratés d'une série, qui ne sont pas retentés pour chaque fichier.
#[derive(Default)]
pub struct FailedDownloads(Vec<(Base, Failure)>);

impl FailedDownloads {
    pub fn get(&self, base: Base) -> Option<Failure> {
        let mut failures = self.0.iter();
        let (_, failure) = failures.find(|(failed, _)| *failed == base)?;
        Some(*failure)
    }
}

/// Pourquoi il n'y a pas de résultat (RG-16).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Failure {
    /// `trivy.exe` est absent, ou bloqué par l'antivirus.
    TrivyNotStarted,
    /// Le fichier d'origine a disparu, ou WSL est arrêté.
    FileUnreadable,
    /// RG-307 : la copie gardée par l'appli a disparu, ou ne s'ouvre plus.
    CopyUnreadable,
    /// RG-292
    NotEnoughSpace(Shortage),
    DiskFull,
    CopyFailed,
    /// RG-254 : aucune base, et rien à télécharger.
    NoBase(Base),
    /// RG-297 : la base est arrivée en entier, mais Trivy n'a pas pu la ranger. Le réseau n'y est pour rien.
    BaseNotInstalled(Base),
    ScanFailed,
}

pub type Outcome = Result<Success, Failure>;

/// Ce qu'il faut télécharger avant un scan.
struct Plan {
    /// Chaque base, avec la place qu'elle occupe déjà.
    downloads: Vec<(Base, u64)>,
    old_bases: Vec<OldBase>,
}

/// Une étape peut échouer, ou être annulée.
pub enum Stop {
    Failed(Failure),
    Cancelled,
}

impl From<Cancelled> for Stop {
    fn from(_: Cancelled) -> Self {
        Self::Cancelled
    }
}

impl From<Failure> for Stop {
    fn from(failure: Failure) -> Self {
        Self::Failed(failure)
    }
}

impl Scanner {
    pub fn run(
        &self,
        request: &Request,
        failed: &mut FailedDownloads,
        keep: &mut Keep<'_>,
        cancel: &Cancel,
    ) -> Result<Outcome, Cancelled> {
        self.track(|| self.scan(request, failed, keep, cancel))
    }

    /// Ce qui entoure chaque passage de Trivy : les restes, et le journal.
    pub(super) fn track<T>(
        &self,
        work: impl FnOnce() -> Result<T, Stop>,
    ) -> Result<Result<T, Failure>, Cancelled> {
        let start = Instant::now();
        // RG-258 : les restes d'un arrêt brutal, puis ceux de ce passage, quelle que soit sa fin.
        self.folders.remove_leftovers();
        let result = work();
        self.folders.remove_leftovers();
        let end = match result {
            Ok(_) => TaskEnd::Done,
            Err(Stop::Failed(_)) => TaskEnd::Failed,
            Err(Stop::Cancelled) => TaskEnd::Cancelled,
        };
        // RG-43 : la durée et l'état, jamais le fichier.
        self.logger.write(Event::Task {
            tool: self.tool,
            end,
            elapsed: start.elapsed(),
        });
        match result {
            Ok(success) => Ok(Ok(success)),
            Err(Stop::Failed(failure)) => Ok(Err(failure)),
            Err(Stop::Cancelled) => Err(Cancelled),
        }
    }

    fn scan(
        &self,
        request: &Request,
        failed: &mut FailedDownloads,
        keep: &mut Keep<'_>,
        cancel: &Cancel,
    ) -> Result<Success, Stop> {
        let sources = find_sources(request)?;
        let files = disk_space::files_size(sources.bytes, request.is_kept);
        let Plan {
            downloads,
            mut old_bases,
        } = self.plan_downloads(request, failed)?;
        // RG-291 : avant de commencer, pour toute l'opération.
        self.check_space(request.preserved_space, &downloads, files)?;

        request.progress.start(Stage::Copying);
        self.create_folders()?;
        let folder = self.folders.scan.join("file");
        // RG-266 : une copie gardée ne change plus, elle est scannée là où elle est.
        let place = if request.is_kept {
            None
        } else {
            let copied = sources.copy(&folder, cancel)?;
            Some(copied.map_err(|error| match error {
                CopyError::Unreadable => Failure::FileUnreadable,
                CopyError::NotWritten(kind) => copy_failure(kind),
            })?)
        };
        let file = match &place {
            Some(place) => folder.join(place),
            None => request.file.clone(),
        };

        for (index, &(base, _)) in downloads.iter().enumerate() {
            // De nouveau : un autre programme a pu remplir le disque entre-temps.
            self.check_space(request.preserved_space, &downloads[index..], files)?;
            old_bases.extend(self.download(base, failed, &request.progress, cancel)?);
        }

        request.progress.start(Stage::Analyzing);
        let answer = self.folders.scan.join("report.json");
        let step = Step::Scan {
            file: &file,
            kind: request.kind,
            report: &answer,
            uses_maven: request.uses_maven,
            dev_dependencies: request.dev_dependencies,
        };
        let ended = self.trivy(step, &request.progress, cancel)?;
        if !ended.is_success {
            return Err(ended.failure_or(Failure::ScanFailed).into());
        }
        let ecosystem = Ecosystem::of(request.kind);
        let report =
            report::read(&answer, ecosystem, ended.not_found).map_err(|_| Failure::ScanFailed)?;
        // RG-639 : sans cette lecture, rien ne dirait que le résultat est incomplet.
        let skipped = skipped_part::find(&file, request.kind, request.dev_dependencies)
            .map_err(|_| Failure::ScanFailed)?;
        let report = report.with_skipped(skipped);
        let success = Success { report, old_bases };
        // RG-256 : annulé au dernier moment, l'ancien résultat reste.
        cancel.check()?;
        let staged = Staged {
            copy: place.as_deref().map(|place| StagedCopy {
                folder: &folder,
                place,
                bytes: sources.bytes,
            }),
            report: &answer,
            success: &success,
        };
        keep(&staged).map_err(|error| copy_failure(error.kind()))?;
        Ok(success)
    }

    /// Les bases à télécharger, avec leur taille actuelle, et celles qui restent périmées (RG-290).
    fn plan_downloads(&self, request: &Request, failed: &FailedDownloads) -> Result<Plan, Failure> {
        let now = Utc::now();
        let mut downloads = Vec::new();
        let mut old_bases = Vec::new();
        for &base in Base::needed_for(request.kind) {
            let failure = failed.get(base);
            let Some(installed) = bases::read(&self.folders, base) else {
                if let Some(failure) = failure {
                    return Err(failure);
                }
                downloads.push((base, 0));
                continue;
            };
            let is_updated = request.base_updates == BaseUpdates::WithScan;
            if is_updated && installed.can_be_updated(now) && failure.is_none() {
                downloads.push((base, installed.bytes));
            } else if installed.is_outdated(now) && (!is_updated || failure.is_some()) {
                old_bases.push(OldBase {
                    base,
                    updated_at: installed.updated_at,
                    has_failed: is_updated,
                });
            }
        }
        Ok(Plan {
            downloads,
            old_bases,
        })
    }

    pub(super) fn create_folders(&self) -> Result<(), Failure> {
        for folder in [
            &self.folders.temporary,
            &self.folders.home,
            &self.folders.scan,
        ] {
            std::fs::create_dir_all(folder).map_err(|error| copy_failure(error.kind()))?;
        }
        Ok(())
    }

    /// RG-291 : `preserved` est ce qui doit rester libre.
    pub(super) fn check_space(
        &self,
        preserved: u64,
        downloads: &[(Base, u64)],
        files: u64,
    ) -> Result<(), Failure> {
        let free = (self.free_space)(&self.folders.cache);
        let operation = disk_space::operation_size(downloads, files);
        disk_space::check(free, operation, preserved).map_err(Failure::NotEnoughSpace)
    }

    /// RG-254 : après un échec, l'ancienne base sert encore, si Trivy ne l'a pas déjà remplacée.
    pub(super) fn download(
        &self,
        base: Base,
        failed: &mut FailedDownloads,
        progress: &Progress,
        cancel: &Cancel,
    ) -> Result<Option<OldBase>, Stop> {
        progress.start(Stage::Downloading(base));
        let ended = self.trivy(Step::Download(base), progress, cancel)?;
        let installed = bases::read(&self.folders, base);
        if ended.is_success && installed.is_some() {
            return Ok(None);
        }
        let failure = ended.failure_or(match progress.snapshot().stage {
            Stage::Installing(_) => Failure::BaseNotInstalled(base),
            _ => Failure::NoBase(base),
        });
        failed.0.push((base, failure));
        match installed {
            Some(old) => Ok(Some(OldBase {
                base,
                updated_at: old.updated_at,
                has_failed: true,
            })),
            None => Err(failure.into()),
        }
    }

    fn trivy(&self, step: Step<'_>, progress: &Progress, cancel: &Cancel) -> Result<Ended, Stop> {
        let ended = running::run(&self.program, step, &self.folders, progress, cancel)?;
        ended.map_err(|_| Failure::TrivyNotStarted.into())
    }
}

impl Ended {
    fn failure_or(&self, other: Failure) -> Failure {
        if self.is_disk_full {
            Failure::DiskFull
        } else {
            other
        }
    }
}

/// RG-307 : la copie gardée et l'original n'ont pas la même raison d'échec, ni le même remède.
fn find_sources(request: &Request) -> Result<Sources, Failure> {
    let sources = Sources::find(&request.file, request.kind);
    if !request.is_kept {
        return sources.map_err(|_| Failure::FileUnreadable);
    }
    // Ouverte tout de suite : sinon, une copie illisible serait un échec de Trivy sans explication.
    let opened = sources.and_then(|sources| File::open(&request.file).map(|_| sources));
    opened.map_err(|_| Failure::CopyUnreadable)
}

pub(super) fn copy_failure(kind: io::ErrorKind) -> Failure {
    match kind {
        io::ErrorKind::StorageFull => Failure::DiskFull,
        _ => Failure::CopyFailed,
    }
}
