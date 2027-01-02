//! Ce que l'outil garde d'une ouverture à l'autre, dans `session/trivy/` (F-57, RG-277) : `list.json`, un
//! dossier par copie dans `files/`, et les réponses de Trivy dans `results/`.
//! Un nouveau scan écrit toujours à côté de l'ancien, qui n'est supprimé qu'une fois la liste enregistrée
//! (RG-288) : après une coupure, l'un des deux est là, entier.

use std::{
    collections::{BTreeSet, HashSet},
    fs, io,
    path::{Path, PathBuf},
    sync::{
        Mutex, MutexGuard, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};

use chrono::Utc;

use super::{Entry, EntryId, KeptCopy, KeptResult, ScanList};
use crate::{
    system::safe_file,
    tools::trivy::domain::{
        results::{
            report::{self, Report},
            version::Ecosystem,
        },
        scan::Staged,
    },
};

#[cfg(test)]
#[path = "kept_scans_test.rs"]
mod kept_scans_test;

const LIST: &str = "list.json";
const TEMPORARY_LIST: &str = "list.tmp";
/// Une liste illisible, mise de côté.
const INVALID_LIST: &str = "list.invalid.json";
/// L'antivirus retient parfois quelques instants un fichier qui vient d'être écrit.
const MOVE_TRIES: u32 = 10;
const MOVE_PAUSE: Duration = Duration::from_millis(100);

/// Lu par l'affichage et modifié par le thread des scans : la liste est derrière un verrou.
pub struct KeptScans {
    folder: PathBuf,
    list: Mutex<ScanList>,
    /// Un seul enregistrement à la fois : le dernier écrit toujours la liste la plus récente.
    writing: Mutex<()>,
    is_failing: AtomicBool,
}

/// Comment la liste a été retrouvée.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Opening {
    New,
    Read,
    /// Illisible : l'outil repart d'une liste vide, et le dit.
    SetAside,
}

impl KeptScans {
    pub fn open(folder: PathBuf) -> (Self, Opening) {
        let (mut list, opening) = match fs::read(folder.join(LIST)) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                (ScanList::default(), Opening::New)
            }
            Err(_) => (ScanList::default(), Opening::SetAside),
            Ok(text) => match serde_json::from_slice::<ScanList>(&text) {
                Ok(list) if list.is_known_version() => (list, Opening::Read),
                _ => (ScanList::default(), Opening::SetAside),
            },
        };
        if opening == Opening::SetAside {
            let _ = fs::rename(folder.join(LIST), folder.join(INVALID_LIST));
        }
        for entry in list.entries_mut() {
            check_files(&folder, entry);
        }
        let scans = Self {
            folder,
            list: Mutex::new(list),
            writing: Mutex::default(),
            is_failing: AtomicBool::new(false),
        };
        (scans, opening)
    }

    /// À ne garder que le temps de lire ou de modifier : le thread des scans attend.
    pub fn list(&self) -> MutexGuard<'_, ScanList> {
        self.list.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Le dernier enregistrement de la liste a échoué.
    pub fn is_failing(&self) -> bool {
        self.is_failing.load(Ordering::Relaxed)
    }

    /// RG-293
    pub fn copies_folder(&self) -> PathBuf {
        copies(&self.folder)
    }

    /// RG-293
    pub fn results_folder(&self) -> PathBuf {
        results(&self.folder)
    }

    /// RG-266 : la copie à scanner de nouveau.
    pub fn copy_of(&self, entry: &Entry) -> Option<PathBuf> {
        let copy = entry.copy.as_ref()?;
        Some(copy_path(&self.folder, copy))
    }

    pub fn save(&self) -> io::Result<()> {
        let _writing = self.writing.lock().unwrap_or_else(PoisonError::into_inner);
        let text = serde_json::to_vec(&*self.list());
        let saved = text.map_err(io::Error::from).and_then(|text| {
            let temporary = self.folder.join(TEMPORARY_LIST);
            safe_file::replace(&temporary, &self.folder.join(LIST), &text)
        });
        self.is_failing.store(saved.is_err(), Ordering::Relaxed);
        saved
    }

    /// RG-265, RG-288 : range un scan réussi. En cas d'erreur, l'ancien résultat est toujours là.
    pub fn keep(&self, id: EntryId, staged: &Staged<'_>) -> io::Result<()> {
        let number = self.free_number();
        let report = result_path(&self.folder, number);
        let folder = copies(&self.folder).join(number.to_string());
        let discard = || {
            let _ = fs::remove_file(&report);
            let _ = fs::remove_dir_all(&folder);
        };
        let bytes = fs::metadata(staged.report)?.len();
        let moved = move_to(staged.report, &report).and_then(|()| match &staged.copy {
            Some(copy) => move_to(copy.folder, &folder),
            None => Ok(()),
        });
        if let Err(error) = moved {
            discard();
            return Err(error);
        }
        let result = KeptResult {
            number,
            bytes,
            scanned_at: Utc::now(),
            summary: staged.success.report.summary(),
            old_bases: staged.success.old_bases.clone(),
            is_unreadable: false,
        };
        let copy = staged.copy.as_ref().map(|copy| KeptCopy {
            number,
            place: copy.place.to_owned(),
            bytes: copy.bytes,
        });
        let has_new_copy = copy.is_some();
        let before = {
            let mut list = self.list();
            let Some(entry) = list.get_mut(id) else {
                drop(list);
                discard();
                return Ok(());
            };
            let before = entry.clone();
            entry.result = Some(result);
            entry.copy = copy.or_else(|| entry.copy.take());
            entry.problem = None;
            before
        };
        if let Err(error) = self.save() {
            if let Some(entry) = self.list().get_mut(id) {
                *entry = before;
            }
            discard();
            return Err(error);
        }
        if let Some(old) = before.result {
            let _ = fs::remove_file(result_path(&self.folder, old.number));
        }
        if let Some(old) = before.copy.filter(|_| has_new_copy) {
            let _ = fs::remove_dir_all(copies(&self.folder).join(old.number.to_string()));
        }
        Ok(())
    }

    /// Un reste impossible à supprimer peut occuper le numéro suivant.
    fn free_number(&self) -> u64 {
        loop {
            let number = self.list().new_number();
            let copy = copies(&self.folder).join(number.to_string());
            if !copy.exists() && !result_path(&self.folder, number).exists() {
                return number;
            }
        }
    }

    /// RG-278 : une erreur marque la ligne « À rescanner ».
    pub fn read_report(&self, id: EntryId) -> io::Result<Report> {
        let kept = self
            .list()
            .get(id)
            .and_then(|entry| Some((entry.kind, entry.result.clone()?)));
        let (kind, result) = kept.ok_or(io::ErrorKind::NotFound)?;
        let path = result_path(&self.folder, result.number);
        let read = report::read(&path, Ecosystem::of(kind), BTreeSet::new());
        match read {
            Ok(mut report) => {
                // RG-283 : une partie n'était que dans les messages de Trivy.
                report.incomplete = result.summary.incomplete;
                // RG-639 : et une autre, dans la copie, peut-être supprimée depuis.
                Ok(report.with_skipped(result.summary.skipped))
            }
            Err(error) => {
                let mut list = self.list();
                let kept = list.get_mut(id).and_then(|entry| entry.result.as_mut());
                if let Some(kept) = kept.filter(|kept| kept.number == result.number) {
                    kept.is_unreadable = true;
                }
                Err(error)
            }
        }
    }

    /// RG-268, RG-287, RG-294 : supprime les fichiers que la liste ne cite plus. Un scan terminé juste
    /// avant une coupure en laisse aussi.
    pub fn remove_unlisted(&self) -> io::Result<()> {
        let mut kept: HashSet<PathBuf> = HashSet::new();
        for entry in self.list().entries() {
            if let Some(copy) = &entry.copy {
                kept.insert(copies(&self.folder).join(copy.number.to_string()));
            }
            if let Some(result) = &entry.result {
                kept.insert(result_path(&self.folder, result.number));
            }
        }
        let mut end = Ok(());
        for folder in [self.copies_folder(), self.results_folder()] {
            let entries = match fs::read_dir(folder) {
                Ok(entries) => entries,
                Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
                Err(error) => return Err(error),
            };
            for entry in entries {
                let path = entry?.path();
                if kept.contains(&path) {
                    continue;
                }
                let removed = if path.is_dir() {
                    fs::remove_dir_all(&path)
                } else {
                    fs::remove_file(&path)
                };
                // Les autres sont supprimés quand même.
                end = end.and(removed);
            }
        }
        end
    }

    /// Enregistre la liste d'abord : après une coupure, elle ne cite jamais un fichier absent.
    pub fn save_and_clean(&self) -> io::Result<()> {
        self.save()?;
        self.remove_unlisted()
    }
}

fn copies(folder: &Path) -> PathBuf {
    folder.join("files")
}

fn results(folder: &Path) -> PathBuf {
    folder.join("results")
}

fn result_path(folder: &Path, number: u64) -> PathBuf {
    results(folder).join(format!("{number}.json"))
}

fn copy_path(folder: &Path, copy: &KeptCopy) -> PathBuf {
    copies(folder)
        .join(copy.number.to_string())
        .join(&copy.place)
}

/// RG-278 : ce qui a disparu ou changé de taille ne bloque pas les autres lignes.
fn check_files(folder: &Path, entry: &mut Entry) {
    let is_present = |copy: &KeptCopy| copy_path(folder, copy).is_file();
    entry.copy = entry.copy.take().filter(is_present);
    if let Some(result) = &mut entry.result {
        let size = fs::metadata(result_path(folder, result.number)).map(|data| data.len());
        result.is_unreadable = !size.is_ok_and(|size| size == result.bytes);
    }
}

/// Les deux sont dans le dossier de l'appli, donc sur le même disque : rien n'est recopié.
fn move_to(from: &Path, to: &Path) -> io::Result<()> {
    if let Some(folder) = to.parent() {
        fs::create_dir_all(folder)?;
    }
    let mut tries = 1;
    loop {
        match fs::rename(from, to) {
            Err(error) if error.kind() == io::ErrorKind::PermissionDenied && tries < MOVE_TRIES => {
                tries += 1;
                thread::sleep(MOVE_PAUSE);
            }
            end => return end,
        }
    }
}
