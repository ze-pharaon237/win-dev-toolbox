//! RG-241 : les fichiers que l'outil accepte, reconnus à leur nom.

use std::path::Path;

use serde::{Deserialize, Serialize};

#[cfg(test)]
#[path = "accepted_file_test.rs"]
mod accepted_file_test;

/// Ces noms sont ceux de la liste gardée (RG-277) : ils ne changent plus.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FileKind {
    PackageLock,
    GradleLock,
    Pom,
    Jar,
}

impl FileKind {
    /// `None` : le fichier est refusé. Windows ne distingue pas les majuscules.
    pub fn of(path: &Path) -> Option<Self> {
        // Un chemin qui n'est pas du texte ne pourrait pas être gardé dans la liste.
        path.to_str()?;
        let name = path.file_name()?.to_str()?.to_lowercase();
        match name.as_str() {
            "package-lock.json" => Some(Self::PackageLock),
            "gradle.lockfile" => Some(Self::GradleLock),
            "pom.xml" => Some(Self::Pom),
            _ if name.ends_with(".jar") => Some(Self::Jar),
            _ => None,
        }
    }
}
