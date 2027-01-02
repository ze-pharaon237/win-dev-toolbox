//! Les notes dans une sauvegarde de l'appli (F-101, F-102). Chiffrée avec le compte Windows, une note serait
//! illisible sur un autre PC : elle y est donc mise en clair, et c'est la sauvegarde qui la protège (RG-770).

use std::{
    fs::{self, File},
    io::{self, Write as _},
    path::Path,
};

use super::{
    EXTENSION, NOTES, OLD_EXTENSION, Stamp, UNSAVED,
    backups::{BASE, read_base, write_base},
    read_start,
};
use crate::{
    core::kept_files::{KeptFiles, Sealing, TakenOut},
    system::folder::SESSION,
    tools::notepad::domain::{markdown::note_format, notes::protection::Protection},
};

#[cfg(test)]
#[path = "portable_test.rs"]
mod portable_test;

/// La copie de secours part du fichier tel qu'il est. Sa date et sa taille ne seront plus les mêmes après la
/// restauration : elles y sont remises à ce moment-là (RG-358).
const SAME: &str = "same";

pub struct PortableNotes;

/// Une note, et la première ligne de sa copie de secours.
struct Parts<'a> {
    base: Option<&'a str>,
    note: &'a [u8],
}

fn folder() -> String {
    format!("{SESSION}/{NOTES}/")
}

/// Le nom d'un fichier de note, et s'il est une copie de secours.
fn find(name: &str) -> Option<(&str, bool)> {
    let name = name.strip_prefix(&folder())?;
    let is_backup = name
        .strip_prefix(UNSAVED)
        .is_some_and(|rest| rest.starts_with('/'));
    let extension = name.rsplit_once('.')?.1;
    [EXTENSION, OLD_EXTENSION]
        .contains(&extension)
        .then_some((name, is_backup))
}

fn parts(bytes: &[u8], is_backup: bool) -> Option<Parts<'_>> {
    if !is_backup {
        return Some(Parts {
            base: None,
            note: bytes,
        });
    }
    let end = bytes.iter().position(|byte| *byte == b'\n')?;
    Some(Parts {
        base: Some(str::from_utf8(&bytes[..end]).ok()?),
        note: &bytes[end + 1..],
    })
}

/// Le mode écrit au début du fichier, sans rien déchiffrer.
fn shown_protection(path: &Path, is_backup: bool) -> Protection {
    let start = read_start(path).unwrap_or_default();
    let parts = parts(&start, is_backup);
    let read = parts.and_then(|parts| note_format::read_name(parts.note).ok());
    read.map(|(_, protection)| protection).unwrap_or_default()
}

impl KeptFiles for PortableNotes {
    fn owns(&self, name: &str) -> bool {
        name.starts_with(&folder())
    }

    fn is_note(&self, name: &str) -> bool {
        find(name).is_some_and(|(name, _)| !name.contains('/'))
    }

    fn sealing(&self, name: &str, path: &Path) -> Option<Sealing> {
        let (_, is_backup) = find(name)?;
        let shown = shown_protection(path, is_backup);
        if !shown.is_encrypted() {
            return None;
        }
        // RG-528 : l'en-tête se change à la main. La partie chiffrée dit si Windows doit me reconnaître.
        let bytes = fs::read(path).unwrap_or_default();
        let parts = parts(&bytes, is_backup);
        let note = parts.and_then(|parts| note_format::read(parts.note).ok());
        let protection = note.map_or(shown, |note| note.protection);
        Some(Sealing {
            method: protection.method(),
        })
    }

    fn take_out(
        &self,
        name: &str,
        path: &Path,
        keeps_encryption: bool,
    ) -> io::Result<Option<TakenOut>> {
        let Some((own_name, is_backup)) = find(name) else {
            return Ok(None);
        };
        let is_encrypted = shown_protection(path, is_backup).is_encrypted();
        if !is_encrypted && !is_backup {
            return Ok(None);
        }
        let bytes = fs::read(path)?;
        let Some(parts) = parts(&bytes, is_backup) else {
            return Ok(None);
        };
        let mut content = Vec::new();
        if let Some(base) = parts.base {
            let name = own_name.rsplit('/').next().unwrap_or_default();
            // Une copie de secours est dans un dossier de celui des notes.
            let notes = path.parent().and_then(Path::parent);
            let original = notes.and_then(|notes| Stamp::of(&notes.join(name)).ok());
            let is_same = original.is_some() && read_base(base).flatten() == original;
            if is_same {
                writeln!(content, "{BASE} {SAME}")?;
            } else {
                writeln!(content, "{base}")?;
            }
        }
        if !is_encrypted {
            content.extend_from_slice(parts.note);
            return Ok(Some(TakenOut {
                content,
                is_sealed: false,
            }));
        }
        // Déjà illisible ici, comme après un changement de PC : copiée telle quelle, rien n'est perdu de plus.
        let Ok(mut note) = note_format::read(parts.note) else {
            return Ok(None);
        };
        if !keeps_encryption {
            note.protection = Protection::None;
        }
        content.extend_from_slice(note_format::write_clear(&note).as_bytes());
        Ok(Some(TakenOut {
            content,
            is_sealed: keeps_encryption,
        }))
    }

    fn put_back(&self, name: &str, content: Vec<u8>) -> Option<Vec<u8>> {
        let (_, is_backup) = find(name)?;
        let parts = parts(&content, is_backup)?;
        let note = note_format::read_clear(parts.note).ok()?;
        let sealed = note_format::write(&note)?;
        Some(match parts.base {
            None => sealed.into_bytes(),
            Some(base) => format!("{base}\n{sealed}").into_bytes(),
        })
    }

    /// RG-358 : une copie de secours dit de quel fichier elle part, avec sa date et sa taille.
    fn arrange(&self, root: &Path) -> io::Result<()> {
        let notes = root.join(SESSION).join(NOTES);
        let backups = match fs::read_dir(notes.join(UNSAVED)) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            entries => entries?,
        };
        let start = format!("{BASE} {SAME}\n");
        for entry in backups {
            let path = entry?.path();
            let bytes = fs::read(&path)?;
            let Some(note) = bytes.strip_prefix(start.as_bytes()) else {
                continue;
            };
            let name = path.file_name().unwrap_or_default();
            let base = write_base(Some(Stamp::of(&notes.join(name))?));
            let modified = fs::metadata(&path)?.modified()?;
            let mut file = File::create(&path)?;
            file.write_all(format!("{base}\n").as_bytes())?;
            file.write_all(note)?;
            file.set_modified(modified)?;
            file.sync_all()?;
        }
        Ok(())
    }

    fn old_caches(&self) -> &'static [&'static str] {
        &[".cache/notepad"]
    }
}
