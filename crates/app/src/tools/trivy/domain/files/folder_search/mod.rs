//! F-51 : cherche les fichiers à scanner dans un dossier et ses sous-dossiers.

use std::{
    fs::{self, DirEntry, FileType},
    io,
    path::{Path, PathBuf},
    sync::{Mutex, PoisonError},
};

use super::accepted_file::FileKind;
use crate::core::worker::{Cancel, Cancelled};

#[cfg(test)]
#[path = "folder_search_test.rs"]
mod folder_search_test;

/// RG-242, RG-643 : jamais parcourus.
const IGNORED: [&str; 13] = [
    "node_modules",
    ".git",
    ".gradle",
    "gradle",
    ".vscode",
    "src",
    // Des bibliothèques installées : PHP, Go, Python, Swift et Dart.
    "vendor",
    "gomod",
    ".venv",
    "venv",
    ".build",
    "Pods",
    ".dart_tool",
];

/// RG-245 : le dossier en cours, écrit par le parcours et lu par l'affichage.
#[derive(Default)]
pub struct CurrentFolder(Mutex<PathBuf>);

impl CurrentFolder {
    fn set(&self, folder: &Path) {
        let mut current = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        folder.clone_into(&mut current);
    }

    pub fn get(&self) -> PathBuf {
        let current = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        current.clone()
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Found {
    /// Triés par chemin.
    pub files: Vec<(PathBuf, FileKind)>,
    /// RG-244
    pub unreadable: usize,
}

/// Ce que donne un choix : un dossier est parcouru, un fichier est accepté ou refusé.
#[derive(Debug, PartialEq, Eq)]
pub enum Answer {
    Files(Found),
    /// RG-636
    NotAccepted,
    /// RG-305
    OwnFile,
    /// Il a disparu, ou WSL est arrêté.
    Unreachable,
}

/// Hors du fil de l'interface : un dossier WSL peut mettre du temps à répondre (RG-07).
/// RG-305 : `own`, les dossiers où l'appli garde ses propres copies.
pub fn look_at(
    chosen: &Path,
    own: &[PathBuf],
    current: &CurrentFolder,
    cancel: &Cancel,
) -> Result<Answer, Cancelled> {
    let Ok(data) = fs::metadata(chosen) else {
        return Ok(Answer::Unreachable);
    };
    // La forme complète des chemins : le même dossier peut s'écrire de plusieurs façons.
    let own: Vec<_> = own
        .iter()
        .filter_map(|path| path.canonicalize().ok())
        .collect();
    if is_inside(chosen, &own) {
        return Ok(Answer::OwnFile);
    }
    if data.is_dir() {
        let found = search(chosen, &own, current, cancel)?;
        return Ok(found.map_or(Answer::Unreachable, Answer::Files));
    }
    let kind = data.is_file().then(|| FileKind::of(chosen));
    let kind = kind.flatten();
    Ok(kind.map_or(Answer::NotAccepted, |kind| {
        Answer::Files(Found {
            files: vec![(chosen.to_owned(), kind)],
            unreadable: 0,
        })
    }))
}

/// Rend une erreur si le dossier choisi est lui-même inaccessible.
fn search(
    root: &Path,
    own: &[PathBuf],
    current: &CurrentFolder,
    cancel: &Cancel,
) -> Result<io::Result<Found>, Cancelled> {
    let mut found = Found::default();
    // Une pile, et non une fonction qui s'appelle elle-même : la profondeur n'a pas de limite.
    let mut waiting = vec![root.to_owned()];
    while let Some(folder) = waiting.pop() {
        cancel.check()?;
        current.set(&folder);
        let entries = match fs::read_dir(&folder) {
            Ok(entries) => entries,
            Err(error) if folder == root => return Ok(Err(error)),
            Err(_) => {
                found.unreadable += 1;
                continue;
            }
        };
        let place = Place::of(&folder);
        let mut is_complete = true;
        for entry in entries {
            cancel.check()?;
            let visited = entry.and_then(|entry| place.visit(&entry));
            match visited {
                Ok(Visited::Nothing) => {}
                Ok(Visited::File(file, kind)) => found.files.push((file, kind)),
                Ok(Visited::Folder(folder)) if is_own(&folder, own) => {}
                Ok(Visited::Folder(folder)) => waiting.push(folder),
                Err(_) => is_complete = false,
            }
        }
        found.unreadable += usize::from(!is_complete);
    }
    found.files.sort_by(|(a, _), (b, _)| a.cmp(b));
    Ok(Ok(found))
}

fn is_inside(path: &Path, own: &[PathBuf]) -> bool {
    let path = path.canonicalize();
    path.is_ok_and(|path| own.iter().any(|own| path.starts_with(own)))
}

/// Le nom d'abord : demander la forme complète de chaque dossier ralentirait le parcours.
fn is_own(folder: &Path, own: &[PathBuf]) -> bool {
    let name = folder.file_name();
    own.iter().any(|own| own.file_name() == name) && is_inside(folder, own)
}

/// RG-243 : ce qui est regardé dépend du dossier.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Place {
    /// Seulement `libs`.
    GradleOutput,
    /// Seulement ses fichiers.
    MavenOutput,
    Other,
}

enum Visited {
    Nothing,
    File(PathBuf, FileKind),
    Folder(PathBuf),
}

impl Place {
    fn of(folder: &Path) -> Self {
        match folder.file_name().and_then(|name| name.to_str()) {
            Some("build") => Self::GradleOutput,
            Some("target") => Self::MavenOutput,
            _ => Self::Other,
        }
    }

    fn visit(self, entry: &DirEntry) -> io::Result<Visited> {
        let path = entry.path();
        let file_type = entry.file_type()?;
        // RG-244 : un lien vers un dossier n'est pas suivi, il pourrait tourner en rond.
        if file_type.is_dir() {
            let name = entry.file_name();
            let is_visited = match self {
                Self::GradleOutput => name == "libs",
                Self::MavenOutput => false,
                Self::Other => !IGNORED.iter().any(|ignored| name == *ignored),
            };
            return Ok(if is_visited {
                Visited::Folder(path)
            } else {
                Visited::Nothing
            });
        }
        if self == Self::GradleOutput {
            return Ok(Visited::Nothing);
        }
        Ok(match FileKind::of(&path) {
            // Un lien vers un fichier est accepté.
            Some(kind) if is_file(&path, file_type) => Visited::File(path, kind),
            _ => Visited::Nothing,
        })
    }
}

/// Un lien cassé n'est pas un dossier illisible : il est ignoré.
fn is_file(path: &Path, file_type: FileType) -> bool {
    if file_type.is_symlink() {
        fs::metadata(path).is_ok_and(|data| data.is_file())
    } else {
        file_type.is_file()
    }
}
