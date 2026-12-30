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
    outside_file::{FileFormat, Original, OutsideFile},
    trash::{self, Kept, RemovedNote},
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
    /// RG-448 : un fichier externe qui n'est pas du texte en UTF-8.
    NotText,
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
    /// RG-445 : partagé de même.
    outside: Arc<Mutex<BTreeMap<NoteId, Followed>>>,
}

/// Un fichier modifié sur place, et son texte tel qu'il est sur le disque.
#[derive(Clone, Debug)]
struct Followed {
    file: OutsideFile,
    original: Arc<Original>,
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
            outside: Arc::default(),
        }
    }

    fn path(&self, id: NoteId) -> PathBuf {
        match self.followed(id) {
            Some(followed) => followed.file.path().to_owned(),
            None => self.notes.join(file_name(id)),
        }
    }

    // --- Fichiers modifiés sur place (RG-445) ---

    fn outsides(&self) -> MutexGuard<'_, BTreeMap<NoteId, Followed>> {
        self.outside.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn followed(&self, id: NoteId) -> Option<Followed> {
        self.outsides().get(&id).cloned()
    }

    pub fn follow_outside(&self, id: NoteId, file: &OutsideFile) {
        self.outsides().insert(
            id,
            Followed {
                file: file.clone(),
                original: Arc::default(),
            },
        );
    }

    pub fn forget_outside(&self, id: NoteId) {
        self.outsides().remove(&id);
        self.known().remove(&id);
    }

    fn set_original(&self, id: NoteId, original: Original) {
        if let Some(followed) = self.outsides().get_mut(&id) {
            followed.original = Arc::new(original);
        }
    }

    /// RG-444 : le contenu d'une nouvelle note.
    pub fn import(&self, path: &Path) -> Result<Note, ReadProblem> {
        let original = read_original(path)?;
        let name = path.file_stem().unwrap_or_default().to_string_lossy();
        Ok(Note {
            name: name.into_owned(),
            lines: original.copy(FileFormat::of(path)),
        })
    }

    fn trash_path(&self, id: NoteId) -> PathBuf {
        self.trash.join(file_name(id))
    }

    fn known(&self) -> MutexGuard<'_, BTreeMap<NoteId, Stamp>> {
        self.known.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Toutes les notes et la corbeille. RG-363 : ce qui y est depuis trop longtemps est effacé.
    pub fn open(&self, today: NaiveDate, kept: Kept) -> Opening {
        let index = Index::read(fs::read(self.notes.join(INDEX)).ok());
        let mut trash = Vec::new();
        for id in ids(&self.trash) {
            let removed_on = index.removed.get(&id).copied().unwrap_or(today);
            // Si l'effacement échoue, la note reste visible, et un nouvel essai aura lieu.
            let days_left = trash::days_left(removed_on, today, kept);
            if days_left.is_some_and(|days| days <= 0) && self.erase(id).is_ok() {
                continue;
            }
            trash.extend(
                entry(&self.trash_path(id), id).map(|entry| RemovedNote { entry, removed_on }),
            );
        }
        let mut notes: Vec<Entry> = ids(&self.notes)
            .into_iter()
            .filter_map(|id| entry(&self.path(id), id))
            .collect();
        for (id, path) in &index.outside {
            // Un numéro ne sert qu'une fois : l'index a pu être changé à la main.
            let is_taken = notes.iter().any(|note| note.id == *id);
            if let Some(file) = OutsideFile::new(Path::new(path)).filter(|_| !is_taken) {
                self.follow_outside(*id, &file);
                notes.push(outside_entry(*id, file));
            }
        }
        Opening {
            notes,
            trash,
            index,
        }
    }

    /// Le nombre de notes et leur taille, sans la corbeille.
    pub fn measure(&self) -> (usize, u64) {
        let stamps = ids(&self.notes).into_iter();
        let stamps = stamps.filter_map(|id| Stamp::of(&self.path(id)).ok());
        stamps.fold((0, 0), |(count, size), stamp| {
            (count + 1, size + stamp.size)
        })
    }

    pub fn folder(&self) -> &Path {
        &self.notes
    }

    /// Pour l'afficher : à partir de là, un changement fait ailleurs sera vu (RG-358).
    pub fn read(&self, id: NoteId) -> Result<Stored, ReadProblem> {
        let path = self.path(id);
        // L'état est relevé avant la lecture : un changement entre les deux sera donc vu.
        let stamp = Stamp::of(&path).map_err(|_| ReadProblem::Unreachable)?;
        let note = match self.followed(id) {
            None => read_note(&path)?,
            Some(followed) => {
                let original = read_original(&path)?;
                let lines = original.lines(followed.file.format);
                self.set_original(id, original);
                Note {
                    name: followed.file.name(),
                    lines,
                }
            }
        };
        let before = self.known().insert(id, stamp);
        Ok(Stored {
            note,
            is_unchanged: before == Some(stamp),
        })
    }

    /// RG-352, « Dupliquer » : le contenu seul.
    pub fn read_copy(&self, id: NoteId) -> Result<Note, ReadProblem> {
        match self.followed(id) {
            None => read_note(&self.path(id)),
            Some(followed) => self.import(followed.file.path()),
        }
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
        let result = match self.followed(id) {
            None => {
                let written = note_format::write(note);
                safe_file::replace(&self.temporary, &path, written.as_bytes())
            }
            Some(followed) => self.save_outside(id, &followed, note),
        };
        let stamp = result
            .and_then(|()| Stamp::of(&path))
            .map_err(|error| failure(&error))?;
        self.known().insert(id, stamp);
        Ok(stamp.seconds())
    }

    fn save_outside(&self, id: NoteId, followed: &Followed, note: &Note) -> io::Result<()> {
        let Followed { file, original } = followed;
        let written = original.write(&note.lines, file.format);
        // Un raccourci vers un autre fichier : c'est cet autre fichier qui change.
        let target = fs::canonicalize(file.path()).unwrap_or_else(|_| file.path().to_owned());
        safe_file::export(&target, &written)?;
        if let Some(original) = Original::read(&written) {
            self.set_original(id, original);
        }
        Ok(())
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
        if let Some(followed) = self.followed(id) {
            return self.copy_aside(id, &followed, other);
        }
        let path = self.path(other);
        match fs::rename(self.path(id), &path) {
            Ok(()) => Ok(entry(&path, other)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(failure(&error)),
        }
    }

    /// RG-445 : un fichier modifié sur place ne change pas de nom. Son autre version devient une note.
    fn copy_aside(
        &self,
        id: NoteId,
        followed: &Followed,
        other: NoteId,
    ) -> Result<Option<Entry>, Failure> {
        let path = followed.file.path();
        let stamp = match Stamp::of(path) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            stamp => stamp.map_err(|error| failure(&error))?,
        };
        let note = self.import(path).map_err(|_| Failure::Other)?;
        self.save(other, &note)?;
        // Cette version est à l'abri : la mienne peut la remplacer.
        self.known().insert(id, stamp);
        Ok(entry(&self.path(other), other))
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
        outside: None,
    })
}

/// RG-445 : un fichier déplacé ou supprimé reste dans la liste, comme illisible.
fn outside_entry(id: NoteId, file: OutsideFile) -> Entry {
    let stamp = Stamp::of(file.path()).ok();
    Entry {
        id,
        name: file.name(),
        modified: stamp.map_or(0, Stamp::seconds),
        has_file: true,
        is_readable: stamp.is_some(),
        outside: Some(file),
    }
}

fn read_original(path: &Path) -> Result<Original, ReadProblem> {
    let bytes = fs::read(path).map_err(|_| ReadProblem::Unreachable)?;
    Original::read(&bytes).ok_or(ReadProblem::NotText)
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
