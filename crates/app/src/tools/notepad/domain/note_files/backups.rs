//! Les copies de secours des notes non enregistrées, dans `session/notes/unsaved/` (RG-458). La première
//! ligne dit de quel état du fichier elles partent, la suite est une note ordinaire.

use std::{
    fs, io,
    path::{Path, PathBuf},
    time::{Duration, UNIX_EPOCH},
};

use super::{NoteFiles, ReadProblem, Stamp, Stored, file_name, ids, read_original};
use crate::{
    system::safe_file,
    tools::notepad::domain::{
        keeping::Failure,
        note_format::{self, Note},
        note_index::NoteId,
        note_list::Entry,
        trash::RemovedNote,
    },
};

#[cfg(test)]
#[path = "backups_test.rs"]
mod backups_test;

const BASE: &str = "base";
/// Elle n'a jamais été enregistrée.
const NO_BASE: &str = "none";

/// Ce qu'une copie contient.
pub(super) struct Backup {
    pub note: Note,
    /// RG-358 : le fichier tel qu'il était. Différent, il a changé ailleurs depuis.
    pub base: Option<Stamp>,
}

impl NoteFiles {
    fn backup_path(&self, id: NoteId) -> PathBuf {
        self.backups.join(file_name(id))
    }

    /// Le fichier de la note n'est pas touché.
    pub fn back_up(&self, id: NoteId, note: &Note) -> io::Result<()> {
        let base = self.known().get(&id).copied();
        let note = Note {
            source: self.exact_source(id, note),
            ..note.clone()
        };
        self.write_backup(id, &note, base)
    }

    pub(super) fn write_backup(
        &self,
        id: NoteId,
        note: &Note,
        base: Option<Stamp>,
    ) -> io::Result<()> {
        let text = format!("{}\n{}", write_base(base), note_format::write(note));
        safe_file::replace(&self.temporary, &self.backup_path(id), text.as_bytes())
    }

    /// Rien s'il n'y en a pas, ou si elle est illisible.
    pub(super) fn backup(&self, id: NoteId) -> Option<Backup> {
        let bytes = fs::read(self.backup_path(id)).ok()?;
        let end = bytes.iter().position(|byte| *byte == b'\n')?;
        Some(Backup {
            base: read_base(str::from_utf8(&bytes[..end]).ok()?)?,
            note: note_format::read(&bytes[end + 1..]).ok()?,
        })
    }

    pub fn forget_backup(&self, id: NoteId) {
        // Le plus souvent, il n'y en a pas.
        let _ = fs::remove_file(self.backup_path(id));
    }

    /// La note, avec les changements de sa copie de secours s'il y en a une.
    pub fn load(&self, id: NoteId) -> Result<Stored, ReadProblem> {
        let before = self.known().get(&id).copied();
        let read = self.read(id);
        let Some(backup) = self.backup(id) else {
            return read;
        };
        // Un fichier changé depuis sera vu au moment d'enregistrer (RG-358).
        self.set_known(id, backup.base);
        let (name, saved_at) = match read {
            Ok(stored) => (stored.note.name, stored.saved_at),
            Err(_) => (backup.note.name.clone(), None),
        };
        Ok(Stored {
            note: Note {
                name,
                ..backup.note
            },
            is_unchanged: before == backup.base,
            saved_at,
            is_backup: true,
        })
    }

    /// RG-457 : enregistrer une note qui n'est pas en mémoire.
    pub fn save_backup(&self, id: NoteId) -> Result<i64, Failure> {
        let backup = self.backup(id).ok_or(Failure::Other)?;
        self.set_known(id, backup.base);
        if let Some(followed) = self.followed(id)
            && let Ok(original) = read_original(followed.file.path())
        {
            // RG-445 : les lignes inchangées en reprennent le texte.
            self.set_original(id, original);
        }
        self.save(id, &backup.note)
    }

    fn set_known(&self, id: NoteId, stamp: Option<Stamp>) {
        let mut known = self.known();
        match stamp {
            Some(stamp) => known.insert(id, stamp),
            None => known.remove(&id),
        };
    }

    /// À l'ouverture : les notes qui en ont une. Certaines n'ont encore aucun autre fichier.
    pub(super) fn list_backups(&self, notes: &mut Vec<Entry>, trash: &[RemovedNote]) {
        for id in ids(&self.backups) {
            let path = self.backup_path(id);
            let (Some(name), Ok(stamp)) = (read_backup_name(&path), Stamp::of(&path)) else {
                continue;
            };
            if trash.iter().any(|removed| removed.entry.id == id) {
                continue;
            }
            let bytes = stamp.bytes();
            if let Some(entry) = notes.iter_mut().find(|entry| entry.id == id) {
                entry.has_backup = true;
                entry.is_readable = true;
                entry.bytes = bytes;
            } else {
                notes.push(Entry {
                    id,
                    name,
                    modified: stamp.seconds(),
                    is_readable: true,
                    has_backup: true,
                    bytes,
                    ..Entry::default()
                });
            }
        }
    }
}

fn read_backup_name(path: &Path) -> Option<String> {
    let start = super::read_start(path)?;
    let end = start.iter().position(|byte| *byte == b'\n')?;
    read_base(str::from_utf8(&start[..end]).ok()?)?;
    note_format::read_name(&start[end + 1..]).ok()
}

fn write_base(base: Option<Stamp>) -> String {
    let Some(stamp) = base else {
        return format!("{BASE} {NO_BASE}");
    };
    let since = stamp.modified.duration_since(UNIX_EPOCH);
    let since = since.unwrap_or_default();
    let (seconds, nanos) = (since.as_secs(), since.subsec_nanos());
    format!("{BASE} {seconds} {nanos} {}", stamp.size)
}

/// Rien si la ligne est abîmée.
fn read_base(line: &str) -> Option<Option<Stamp>> {
    let rest = line.strip_prefix(BASE)?.strip_prefix(' ')?;
    if rest == NO_BASE {
        return Some(None);
    }
    let mut numbers = rest.split(' ');
    let seconds = numbers.next()?.parse().ok()?;
    let nanos: u32 = numbers.next()?.parse().ok()?;
    let size = numbers.next()?.parse().ok()?;
    let since = Duration::from_secs(seconds).checked_add(Duration::from_nanos(nanos.into()))?;
    Some(Some(Stamp {
        modified: UNIX_EPOCH.checked_add(since)?,
        size,
    }))
}
