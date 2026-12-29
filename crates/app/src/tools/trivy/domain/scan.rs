//! Le déroulé d'un scan : copier, préparer les bases, analyser, puis tout ranger (F-50, F-52).
//! Lancé dans le thread de l'outil : jamais deux scans en même temps (RG-249).

use std::{
    io,
    path::{Path, PathBuf},
    sync::Arc,
    time::Instant,
};

use chrono::{DateTime, Utc};

use super::{
    accepted_file::FileKind,
    bases::{self, Base, Folders},
    command::Step,
    disk_space::{self, Shortage},
    progress::{Progress, Stage},
    report::{self, Report},
    running::{self, Ended},
    scan_copy::{CopyError, Sources},
    settings::BaseUpdates,
};
use crate::core::{
    logger::{Event, Logger, TaskEnd},
    worker::{Cancel, Cancelled},
};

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
    pub kind: FileKind,
    /// RG-285 : j'ai accepté que Trivy contacte les dépôts Maven.
    pub uses_maven: bool,
    /// Les bibliothèques de développement ou de test, selon les réglages (RG-290, RG-298).
    pub dev_dependencies: bool,
    pub base_updates: BaseUpdates,
    /// RG-291 : ce qui doit rester libre, en octets.
    pub preserved_space: u64,
    pub progress: Arc<Progress>,
}

/// RG-254 : le scan a utilisé une base périmée.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OldBase {
    pub base: Base,
    pub updated_at: DateTime<Utc>,
    /// Faux si le réglage est « À la main » (RG-290).
    pub has_failed: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Success {
    pub report: Report,
    pub old_bases: Vec<OldBase>,
}

/// Pourquoi il n'y a pas de résultat (RG-16).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    /// `trivy.exe` est absent, ou bloqué par l'antivirus.
    TrivyNotStarted,
    /// Le fichier d'origine a disparu, ou WSL est arrêté.
    FileUnreadable,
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

/// Une étape peut échouer, ou être annulée.
enum Stop {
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
    pub fn run(&self, request: &Request, cancel: &Cancel) -> Result<Outcome, Cancelled> {
        let start = Instant::now();
        // RG-258 : les restes d'un arrêt brutal, puis ceux de ce scan, quelle que soit sa fin.
        self.folders.remove_leftovers();
        let result = self.scan(request, cancel);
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

    fn scan(&self, request: &Request, cancel: &Cancel) -> Result<Success, Stop> {
        let sources =
            Sources::find(&request.file, request.kind).map_err(|_| Failure::FileUnreadable)?;
        let (downloads, mut old_bases) = self.plan_downloads(request);
        // RG-291 : avant de commencer, pour toute l'opération.
        self.check_space(request, &downloads, sources.bytes)?;

        request.progress.start(Stage::Copying);
        for folder in [
            &self.folders.temporary,
            &self.folders.home,
            &self.folders.scan,
        ] {
            std::fs::create_dir_all(folder).map_err(|error| copy_failure(error.kind()))?;
        }
        let file = sources
            .copy(&self.folders.scan.join("file"), cancel)?
            .map_err(|error| match error {
                CopyError::Unreadable => Failure::FileUnreadable,
                CopyError::NotWritten(kind) => copy_failure(kind),
            })?;

        for (index, &(base, _)) in downloads.iter().enumerate() {
            // De nouveau : un autre programme a pu remplir le disque entre-temps.
            self.check_space(request, &downloads[index..], sources.bytes)?;
            old_bases.extend(self.download(base, &request.progress, cancel)?);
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
        let report = report::read(&answer, ended.not_found).map_err(|_| Failure::ScanFailed)?;
        Ok(Success { report, old_bases })
    }

    /// Les bases à télécharger, avec leur taille actuelle, et celles qui restent périmées (RG-290).
    fn plan_downloads(&self, request: &Request) -> (Vec<(Base, u64)>, Vec<OldBase>) {
        let now = Utc::now();
        let mut downloads = Vec::new();
        let mut old_bases = Vec::new();
        for &base in Base::needed_for(request.kind) {
            let Some(installed) = bases::read(&self.folders, base) else {
                downloads.push((base, 0));
                continue;
            };
            if request.base_updates == BaseUpdates::WithScan && installed.can_be_updated(now) {
                downloads.push((base, installed.bytes));
            } else if request.base_updates == BaseUpdates::ByHand && installed.is_outdated(now) {
                old_bases.push(OldBase {
                    base,
                    updated_at: installed.updated_at,
                    has_failed: false,
                });
            }
        }
        (downloads, old_bases)
    }

    fn check_space(
        &self,
        request: &Request,
        downloads: &[(Base, u64)],
        copy: u64,
    ) -> Result<(), Failure> {
        let free = (self.free_space)(&self.folders.cache);
        let operation = disk_space::operation_size(downloads, copy);
        disk_space::check(free, operation, request.preserved_space).map_err(Failure::NotEnoughSpace)
    }

    /// RG-254 : après un échec, l'ancienne base sert encore, si Trivy ne l'a pas déjà remplacée.
    fn download(
        &self,
        base: Base,
        progress: &Progress,
        cancel: &Cancel,
    ) -> Result<Option<OldBase>, Stop> {
        progress.start(Stage::Downloading(base));
        let ended = self.trivy(Step::Download(base), progress, cancel)?;
        let installed = bases::read(&self.folders, base);
        match installed {
            Some(_) if ended.is_success => Ok(None),
            Some(old) => Ok(Some(OldBase {
                base,
                updated_at: old.updated_at,
                has_failed: true,
            })),
            None => {
                let failure = match progress.snapshot().stage {
                    Stage::Installing(_) => Failure::BaseNotInstalled(base),
                    _ => Failure::NoBase(base),
                };
                Err(ended.failure_or(failure).into())
            }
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

fn copy_failure(kind: io::ErrorKind) -> Failure {
    match kind {
        io::ErrorKind::StorageFull => Failure::DiskFull,
        _ => Failure::CopyFailed,
    }
}
