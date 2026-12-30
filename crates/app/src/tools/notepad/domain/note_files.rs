//! Les fichiers des notes, dans `session/notes/` (F-71, F-72). Sans egui (RG-19).
//! Tout ce qui est ici attend le disque : le thread de l'outil s'en charge (RG-360).

use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::{self, Read as _},
    path::{Path, PathBuf},
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::{SystemTime, UNIX_EPOCH},
};

use chrono::NaiveDate;

use super::{
    keeping::Failure,
    note_format::{self, FormatError, LONGEST_HEADER, Note},
    note_index::{Index, NoteId},
    note_list::Entry,
    trash::{self, RemovedNote},
};
use crate::system::{
    folder::{CACHE, SESSION},
    safe_file,
};

#[cfg(test)]
#[path = "note_files_test.rs"]
mod note_files_test;

const NOTES: &str = "notes";
const TRASH: &str = "trash";
const EXTENSION: &str = "note";
const INDEX: &str = "index.json";
const TOOL: &str = "notepad";
const TEMPORARY: &str = "writing.tmp";

/// L'état du fichier tel que l'appli l'a lu ou écrit. RG-358 : différent, il a changé ailleurs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Stamp {
    modified: SystemTime,
    size: u64,
}

impl Stamp {
    fn of(path: &Path) -> io::Result<Self> {
        let metadata = fs::metadata(path)?;
        Ok(Self {
            modified: metadata.modified()?,
            size: metadata.len(),
        })
    }

    /// En secondes depuis 1970.
    fn seconds(self) -> i64 {
        let since = self.modified.duration_since(UNIX_EPOCH).unwrap_or_default();
        i64::try_from(since.as_secs()).unwrap_or(i64::MAX)
    }
}

/// Une note lue sur le disque.
#[derive(Debug)]
pub struct Stored {
    pub note: Note,
    /// Le fichier est tel que l'appli l'a laissé (RG-420).
    pub is_unchanged: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadProblem {
    Format(FormatError),
    /// Le disque ou les droits.
    Unreachable,
}

/// Ce qui est trouvé à l'ouverture de l'outil. Le texte des notes n'est pas lu.
#[derive(Debug)]
pub struct Opening {
    pub notes: Vec<Entry>,
    pub trash: Vec<RemovedNote>,
    pub index: Index,
}

#[derive(Clone)]
pub struct NoteFiles {
    notes: PathBuf,
    trash: PathBuf,
    temporary: PathBuf,
    /// RG-358 : les fichiers que l'appli a lus ou écrits. Partagé par les copies de `NoteFiles`.
    known: Arc<Mutex<BTreeMap<NoteId, Stamp>>>,
}

impl NoteFiles {
    /// `root` est le dossier de l'appli, modifiable (RG-41).
    pub fn new(root: &Path) -> Self {
        let notes = root.join(SESSION).join(NOTES);
        Self {
            trash: notes.join(TRASH),
            notes,
            temporary: root.join(CACHE).join(TOOL).join(TEMPORARY),
            known: Arc::default(),
        }
    }

    fn path(&self, id: NoteId) -> PathBuf {
        self.notes.join(file_name(id))
    }

    fn trash_path(&self, id: NoteId) -> PathBuf {
        self.trash.join(file_name(id))
    }

    fn known(&self) -> MutexGuard<'_, BTreeMap<NoteId, Stamp>> {
        self.known.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Toutes les notes et la corbeille. RG-363 : ce qui y est depuis trop longtemps est effacé.
    pub fn open(&self, today: NaiveDate) -> Opening {
        let index = Index::read(fs::read(self.notes.join(INDEX)).ok());
        let mut trash = Vec::new();
        for id in ids(&self.trash) {
            let removed_on = index.removed.get(&id).copied().unwrap_or(today);
            // Si l'effacement échoue, la note reste visible, et un nouvel essai aura lieu.
            if trash::days_left(removed_on, today) <= 0 && self.erase(id).is_ok() {
                continue;
            }
            trash.extend(
                entry(&self.trash_path(id), id).map(|entry| RemovedNote { entry, removed_on }),
            );
        }
        let notes = ids(&self.notes).into_iter();
        Opening {
            notes: notes.filter_map(|id| entry(&self.path(id), id)).collect(),
            trash,
            index,
        }
    }

    /// Pour l'afficher : à partir de là, un changement fait ailleurs sera vu (RG-358).
    pub fn read(&self, id: NoteId) -> Result<Stored, ReadProblem> {
        let path = self.path(id);
        // L'état est relevé avant la lecture : un changement entre les deux sera donc vu.
        let stamp = Stamp::of(&path).map_err(|_| ReadProblem::Unreachable)?;
        let note = read_note(&path)?;
        let before = self.known().insert(id, stamp);
        Ok(Stored {
            note,
            is_unchanged: before == Some(stamp),
        })
    }

    /// RG-352, « Dupliquer » : le contenu seul.
    pub fn read_copy(&self, id: NoteId) -> Result<Note, ReadProblem> {
        read_note(&self.path(id))
    }

    /// Rend la date du fichier, en secondes.
    pub fn save(&self, id: NoteId, note: &Note) -> Result<i64, Failure> {
        let path = self.path(id);
        let known = self.known().get(&id).copied();
        match Stamp::of(&path) {
            Ok(found) if Some(found) != known => return Err(Failure::ChangedOutside),
            // Un fichier supprimé ailleurs est réécrit : rien n'est écrasé.
            _ => {}
        }
        let written = note_format::write(note);
        let stamp = safe_file::replace(&self.temporary, &path, written.as_bytes())
            .and_then(|()| Stamp::of(&path))
            .map_err(|error| failure(&error))?;
        self.known().insert(id, stamp);
        Ok(stamp.seconds())
    }

    /// Une note qui n'est pas en mémoire. Son nom est dans son fichier.
    pub fn rename(&self, id: NoteId, name: String) -> Result<i64, Failure> {
        let stored = self.read(id).map_err(|_| Failure::Other)?;
        let lines = stored.note.lines;
        self.save(id, &Note { name, lines })
    }

    /// RG-355. Sans gravité en cas d'échec : les notes seront toutes retrouvées.
    pub fn save_index(&self, index: &Index) {
        if let Ok(bytes) = serde_json::to_vec(index) {
            let _ = safe_file::replace(&self.temporary, &self.notes.join(INDEX), &bytes);
        }
    }

    /// RG-358, « Garder ma version » : l'autre passe dans la note `other`, telle quelle. Rien si le
    /// fichier n'existe plus.
    pub fn move_aside(&self, id: NoteId, other: NoteId) -> Result<Option<Entry>, Failure> {
        let path = self.path(other);
        match fs::rename(self.path(id), &path) {
            Ok(()) => Ok(entry(&path, other)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(failure(&error)),
        }
    }

    // --- Corbeille (RG-361 à RG-363) ---

    /// `unsaved` : ce qui n'est pas encore dans son fichier.
    pub fn remove(&self, id: NoteId, unsaved: Option<&Note>) -> Result<(), Failure> {
        if let Some(note) = unsaved {
            self.save(id, note)?;
        }
        fs::create_dir_all(&self.trash)
            .and_then(|()| fs::rename(self.path(id), self.trash_path(id)))
            .map_err(|error| failure(&error))
    }

    pub fn restore(&self, id: NoteId) -> Result<(), Failure> {
        let (path, removed) = (self.path(id), self.trash_path(id));
        if path.exists() {
            // Elle n'a jamais pu être déplacée. Sinon, un renommage remplacerait sans rien dire un
            // fichier déposé là entre-temps.
            return if removed.exists() {
                Err(Failure::Other)
            } else {
                Ok(())
            };
        }
        fs::rename(removed, path).map_err(|error| failure(&error))
    }

    pub fn erase(&self, id: NoteId) -> Result<(), Failure> {
        match fs::remove_file(self.trash_path(id)) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(failure(&error)),
            _ => Ok(()),
        }
    }
}

fn file_name(id: NoteId) -> String {
    format!("{id}.{EXTENSION}")
}

/// Les notes d'un dossier. Tout autre fichier est ignoré.
fn ids(folder: &Path) -> Vec<NoteId> {
    let entries = fs::read_dir(folder).into_iter().flatten().flatten();
    let ids = entries.filter_map(|entry| {
        let name = entry.file_name();
        let id = name.to_str()?.strip_suffix(EXTENSION)?.strip_suffix('.')?;
        id.parse().ok()
    });
    ids.collect()
}

fn read_note(path: &Path) -> Result<Note, ReadProblem> {
    let bytes = fs::read(path).map_err(|_| ReadProblem::Unreachable)?;
    note_format::read(&bytes).map_err(ReadProblem::Format)
}

/// La ligne d'une note dans la liste. Seul le début de son fichier est lu.
fn entry(path: &Path, id: NoteId) -> Option<Entry> {
    // Disparu entre-temps.
    let stamp = Stamp::of(path).ok()?;
    let name = read_name(path);
    let is_readable = name.is_some();
    Some(Entry {
        id,
        // RG-417 : sans nom lisible, celui du fichier.
        name: name
            .filter(|name| !name.trim().is_empty())
            .unwrap_or_else(|| file_name(id)),
        modified: stamp.seconds(),
        has_file: true,
        is_readable,
    })
}

fn read_name(path: &Path) -> Option<String> {
    let mut start = Vec::new();
    let file = File::open(path).ok()?;
    let limit = u64::try_from(LONGEST_HEADER).ok()?;
    file.take(limit).read_to_end(&mut start).ok()?;
    note_format::read_name(&start).ok()
}

fn failure(error: &io::Error) -> Failure {
    match error.kind() {
        io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded => Failure::DiskFull,
        _ => Failure::Other,
    }
}
