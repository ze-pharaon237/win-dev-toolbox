//! RG-241 : les fichiers que l'outil accepte, reconnus à leur nom.

use std::path::Path;

#[cfg(test)]
#[path = "accepted_file_test.rs"]
mod accepted_file_test;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileKind {
    PackageLock,
    GradleLock,
    Pom,
    Jar,
}

impl FileKind {
    /// `None` : le fichier est refusé. Windows ne distingue pas les majuscules.
    pub fn of(path: &Path) -> Option<Self> {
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
