//! RG-240 : un fichier est copié dans l'appli, et c'est la copie qui est scannée.

use std::{
    fs::{self, File},
    io::{self, Read as _, Write as _},
    path::{Path, PathBuf},
};

use super::{accepted_file::FileKind, pom_parents};
use crate::core::worker::{Cancel, Cancelled};

#[cfg(test)]
#[path = "scan_copy_test.rs"]
mod scan_copy_test;

/// Copié d'un coup, entre deux contrôles de « Annuler ».
const CHUNK: usize = 1024 * 1024;

/// Les fichiers à copier : celui qui est choisi en premier, puis ses parents (RG-282).
pub struct Sources {
    files: Vec<PathBuf>,
    pub bytes: u64,
}

#[derive(Debug)]
pub enum CopyError {
    /// Le fichier d'origine a disparu, ou WSL est arrêté.
    Unreadable,
    /// Le disque de l'appli refuse la copie.
    NotWritten(io::ErrorKind),
}

impl Sources {
    pub fn find(file: &Path, kind: FileKind) -> io::Result<Self> {
        let files = match kind {
            FileKind::Pom => pom_parents::with_parents(file)?,
            _ => vec![file.to_owned()],
        };
        let mut bytes = 0;
        for file in &files {
            let data = fs::metadata(file)?;
            if !data.is_file() {
                return Err(io::ErrorKind::InvalidInput.into());
            }
            bytes += data.len();
        }
        Ok(Self { files, bytes })
    }

    /// RG-282 : les fichiers gardent leur place les uns par rapport aux autres. Rend la place de la
    /// copie du fichier choisi, dans `folder`.
    pub fn copy(
        &self,
        folder: &Path,
        cancel: &Cancel,
    ) -> Result<Result<PathBuf, CopyError>, Cancelled> {
        let Some(common) = self.common_folder() else {
            return Ok(Err(CopyError::Unreadable));
        };
        let mut first = None;
        for file in &self.files {
            // Un parent sur un autre disque n'a pas de place par rapport au premier.
            let Ok(place) = file.strip_prefix(&common) else {
                continue;
            };
            let target = folder.join(place);
            if let Err(error) = copy_file(file, &target, cancel)? {
                return Ok(Err(error));
            }
            first.get_or_insert_with(|| place.to_owned());
        }
        Ok(first.ok_or(CopyError::Unreadable))
    }

    /// Le dossier le plus proche qui contient tous les fichiers du même disque que le premier.
    fn common_folder(&self) -> Option<PathBuf> {
        let mut common = self.files.first()?.parent()?.to_owned();
        for file in &self.files {
            let mut folder = common.as_path();
            while !file.starts_with(folder) {
                match folder.parent() {
                    Some(parent) => folder = parent,
                    None => break,
                }
            }
            if file.starts_with(folder) {
                common = folder.to_owned();
            }
        }
        Some(common)
    }
}

/// Morceau par morceau : la copie d'un gros `.jar` s'arrête dès que je clique sur « Annuler ».
fn copy_file(from: &Path, to: &Path, cancel: &Cancel) -> Result<Result<(), CopyError>, Cancelled> {
    let not_written = |error: io::Error| Ok(Err(CopyError::NotWritten(error.kind())));
    let Ok(mut source) = File::open(from) else {
        return Ok(Err(CopyError::Unreadable));
    };
    if let Some(folder) = to.parent()
        && let Err(error) = fs::create_dir_all(folder)
    {
        return not_written(error);
    }
    let mut target = match File::create(to) {
        Ok(target) => target,
        Err(error) => return not_written(error),
    };
    let mut chunk = vec![0; CHUNK];
    loop {
        cancel.check()?;
        let size = match source.read(&mut chunk) {
            Ok(0) => return Ok(Ok(())),
            Ok(size) => size,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(_) => return Ok(Err(CopyError::Unreadable)),
        };
        if let Err(error) = target.write_all(&chunk[..size]) {
            return not_written(error);
        }
    }
}
