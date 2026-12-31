//! Une série de scans, un fichier après l'autre (RG-249). Chaque résultat est rangé dès qu'il est là.

use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};

use super::{FailedDownloads, Failure, OldBase, Request, Scanner, Staged, progress::Progress};
use crate::{
    core::worker::{Cancel, Cancelled},
    tools::trivy::domain::{
        files::accepted_file::FileKind,
        scan_list::{EntryId, Problem, kept_scans::KeptScans},
        settings::TrivySettings,
    },
};

#[cfg(test)]
#[path = "series_test.rs"]
mod series_test;

#[derive(Clone, Debug)]
pub struct Item {
    /// Sa ligne dans la liste.
    pub id: EntryId,
    pub kind: FileKind,
    /// RG-266 : la copie gardée, ou `None` pour reprendre l'original.
    pub kept_copy: Option<PathBuf>,
}

pub struct Series {
    pub items: Vec<Item>,
    /// RG-285
    pub uses_maven: bool,
    /// RG-290 : ceux du moment où la série commence.
    pub settings: TrivySettings,
    pub scans: Arc<KeptScans>,
    pub live: Arc<Live>,
}

/// Lu par l'affichage pendant la série.
#[derive(Default)]
pub struct Live {
    pub progress: Arc<Progress>,
    /// Le rang du fichier en cours, à partir de zéro.
    current: AtomicUsize,
}

impl Live {
    pub fn current(&self) -> usize {
        self.current.load(Ordering::Relaxed)
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct SeriesEnd {
    pub failures: Vec<(EntryId, Failure)>,
    /// RG-254 : une fois par base.
    pub old_bases: Vec<OldBase>,
}

pub fn run(scanner: &Scanner, series: &Series, cancel: &Cancel) -> Result<SeriesEnd, Cancelled> {
    let scans = &series.scans;
    // Les nouvelles lignes. Un échec est retenu par `scans`, et affiché.
    let _ = scans.save();
    let mut failed = FailedDownloads::default();
    let mut end = SeriesEnd::default();
    let result = scan_all(scanner, series, &mut failed, &mut end, cancel);
    // Aussi après une annulation : les lignes ont changé d'état.
    let _ = scans.save();
    result.map(|()| end)
}

fn scan_all(
    scanner: &Scanner,
    series: &Series,
    failed: &mut FailedDownloads,
    end: &mut SeriesEnd,
    cancel: &Cancel,
) -> Result<(), Cancelled> {
    let scans = &series.scans;
    for (index, item) in series.items.iter().enumerate() {
        cancel.check()?;
        series.live.current.store(index, Ordering::Relaxed);
        let original = scans.list().get(item.id).map(|entry| entry.file.clone());
        let Some(original) = original else { continue };
        let request = Request {
            is_kept: item.kept_copy.is_some(),
            file: item.kept_copy.clone().unwrap_or(original),
            kind: item.kind,
            uses_maven: series.uses_maven,
            dev_dependencies: series.settings.includes_dev_dependencies(item.kind),
            base_updates: series.settings.base_updates,
            preserved_space: series.settings.free_space(),
            progress: Arc::clone(&series.live.progress),
        };
        let mut keep = |staged: &Staged<'_>| scans.keep(item.id, staged);
        match scanner.run(&request, failed, &mut keep, cancel)? {
            Ok(success) => {
                for old in success.old_bases {
                    if !end.old_bases.contains(&old) {
                        end.old_bases.push(old);
                    }
                }
            }
            Err(failure) => {
                end.failures.push((item.id, failure));
                // RG-292 : les suivants ne tiendraient pas non plus. Sinon, RG-249 : la série continue.
                let is_last = matches!(failure, Failure::NotEnoughSpace(_));
                let concerned = if is_last {
                    &series.items[index..]
                } else {
                    &series.items[index..=index]
                };
                let mut list = scans.list();
                for item in concerned {
                    if let Some(entry) = list.get_mut(item.id) {
                        entry.problem = Some(Problem::Failed(failure));
                    }
                }
                if is_last {
                    break;
                }
            }
        }
    }
    Ok(())
}
