//! Les fichiers des notes, dans `session/notes/` (F-71). Sans egui (RG-19).
//! Tout ce qui est ici attend le disque : le thread de l'outil s'en charge (RG-360).

use std::{
    collections::BTreeSet,
    fs, io,
    path::{Path, PathBuf},
    time::SystemTime,
};

use serde::{Deserialize, Serialize};

use super::{
    keeping::Failure,
    note_format::{self, FormatError, Note},
    note_text::Place,
};
use crate::system::{
    folder::{CACHE, SESSION},
    safe_file,
};

#[cfg(test)]
#[path = "note_files_test.rs"]
mod note_files_test;

const NOTES: &str = "notes";
const EXTENSION: &str = "note";
const INDEX: &str = "index.json";
const TOOL: &str = "notepad";
const TEMPORARY: &str = "writing.tmp";

pub type NoteId = u32;

/// L'état du fichier tel que l'appli l'a lu ou écrit. RG-358 : différent, il a changé ailleurs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stamp {
    modified: SystemTime,
    size: u64,
}

/// RG-355 : où j'en étais.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Position {
    pub cursor_line: usize,
    pub cursor_at: usize,
    /// La première ligne affichée.
    pub top_line: usize,
}

impl Position {
    pub fn cursor(self) -> Place {
        Place::new(self.cursor_line, self.cursor_at)
    }
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Index {
    shown: Option<NoteId>,
    position: Position,
}

/// Une note lue sur le disque.
#[derive(Debug)]
pub struct Stored {
    pub note: Note,
    pub stamp: Stamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadProblem {
    Format(FormatError),
    /// Le disque ou les droits.
    Unreachable,
}

/// Ce qui est trouvé à l'ouverture de l'outil.
#[derive(Debug)]
pub struct Opening {
    pub id: NoteId,
    /// Rien : la note `id` est à créer, et n'a pas encore de fichier.
    pub stored: Option<Stored>,
    pub position: Position,
    /// RG-359 : la note que je devais retrouver n'a pas pu être lue. Son fichier reste tel quel.
    pub problem: Option<ReadProblem>,
}

#[derive(Clone)]
pub struct NoteFiles {
    notes: PathBuf,
    temporary: PathBuf,
}

impl NoteFiles {
    /// `root` est le dossier de l'appli, modifiable (RG-41).
    pub fn new(root: &Path) -> Self {
        Self {
            notes: root.join(SESSION).join(NOTES),
            temporary: root.join(CACHE).join(TOOL).join(TEMPORARY),
        }
    }

    fn path(&self, id: NoteId) -> PathBuf {
        self.notes.join(format!("{id}.{EXTENSION}"))
    }

    fn ids(&self) -> BTreeSet<NoteId> {
        let entries = fs::read_dir(&self.notes).into_iter().flatten().flatten();
        entries
            .filter_map(|entry| {
                let name = entry.file_name();
                let id = name.to_str()?.strip_suffix(EXTENSION)?.strip_suffix('.')?;
                id.parse().ok()
            })
            .collect()
    }

    fn next_id(&self) -> NoteId {
        self.ids().last().map_or(1, |last| last.saturating_add(1))
    }

    /// La note de la dernière fois, ou la première. RG-359 : si elle est illisible, une nouvelle.
    pub fn open(&self) -> Opening {
        let index = fs::read(self.notes.join(INDEX)).ok();
        let index: Index = index
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        let ids = self.ids();
        let shown = index.shown.filter(|id| ids.contains(id));
        let Some(id) = shown.or_else(|| ids.first().copied()) else {
            return Opening {
                id: 1,
                stored: None,
                position: Position::default(),
                problem: None,
            };
        };
        match self.read(id) {
            Ok(stored) => Opening {
                id,
                stored: Some(stored),
                position: index.position,
                problem: None,
            },
            Err(problem) => Opening {
                id: self.next_id(),
                stored: None,
                position: Position::default(),
                problem: Some(problem),
            },
        }
    }

    pub fn read(&self, id: NoteId) -> Result<Stored, ReadProblem> {
        let path = self.path(id);
        // L'état est relevé avant la lecture : un changement entre les deux sera donc vu.
        let stamp = stamp(&path).map_err(|_| ReadProblem::Unreachable)?;
        let bytes = fs::read(&path).map_err(|_| ReadProblem::Unreachable)?;
        let note = note_format::read(&bytes).map_err(ReadProblem::Format)?;
        Ok(Stored { note, stamp })
    }

    /// `known` : l'état du fichier que l'appli connaît, s'il existe déjà.
    pub fn save(&self, id: NoteId, note: &Note, known: Option<Stamp>) -> Result<Stamp, Failure> {
        let path = self.path(id);
        match stamp(&path) {
            Ok(found) if Some(found) != known => return Err(Failure::ChangedOutside),
            // Un fichier supprimé ailleurs est réécrit : rien n'est écrasé.
            _ => {}
        }
        let written = note_format::write(note);
        safe_file::replace(&self.temporary, &path, written.as_bytes())
            .and_then(|()| stamp(&path))
            .map_err(|error| failure(&error))
    }

    /// RG-355. Sans gravité en cas d'échec : la note s'ouvrira au début.
    pub fn save_position(&self, id: NoteId, position: Position) {
        let index = Index {
            shown: Some(id),
            position,
        };
        if let Ok(bytes) = serde_json::to_vec(&index) {
            let _ = safe_file::replace(&self.temporary, &self.notes.join(INDEX), &bytes);
        }
    }

    /// RG-358, « Garder ma version » : l'autre passe dans une nouvelle note, telle quelle.
    pub fn move_aside(&self, id: NoteId) -> Result<(), Failure> {
        let other = self.path(self.next_id());
        match fs::rename(self.path(id), other) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(failure(&error)),
            _ => Ok(()),
        }
    }
}

fn stamp(path: &Path) -> io::Result<Stamp> {
    let metadata = fs::metadata(path)?;
    Ok(Stamp {
        modified: metadata.modified()?,
        size: metadata.len(),
    })
}

fn failure(error: &io::Error) -> Failure {
    match error.kind() {
        io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded => Failure::DiskFull,
        _ => Failure::Other,
    }
}
