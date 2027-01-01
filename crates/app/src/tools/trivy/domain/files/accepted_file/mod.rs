//! RG-636 : les fichiers que l'outil accepte, reconnus à leur nom.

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
    YarnLock,
    PnpmLock,
    BunLock,
    GoMod,
    CargoLock,
    ComposerLock,
    PubspecLock,
    PackageResolved,
    PodfileLock,
    JuliaManifest,
    Requirements,
    PipfileLock,
    PoetryLock,
    UvLock,
    Pylock,
}

/// Les noms que Trivy reconnaît, avec leurs majuscules. Un `.jar` a n'importe quel nom.
const NAMES: [(&str, FileKind); 18] = [
    ("package-lock.json", FileKind::PackageLock),
    ("yarn.lock", FileKind::YarnLock),
    ("pnpm-lock.yaml", FileKind::PnpmLock),
    ("bun.lock", FileKind::BunLock),
    ("gradle.lockfile", FileKind::GradleLock),
    ("pom.xml", FileKind::Pom),
    ("requirements.txt", FileKind::Requirements),
    ("Pipfile.lock", FileKind::PipfileLock),
    ("poetry.lock", FileKind::PoetryLock),
    ("uv.lock", FileKind::UvLock),
    ("pylock.toml", FileKind::Pylock),
    ("go.mod", FileKind::GoMod),
    ("Cargo.lock", FileKind::CargoLock),
    ("composer.lock", FileKind::ComposerLock),
    ("pubspec.lock", FileKind::PubspecLock),
    ("Package.resolved", FileKind::PackageResolved),
    ("Podfile.lock", FileKind::PodfileLock),
    ("Manifest.toml", FileKind::JuliaManifest),
];

/// Pour la fenêtre de choix de Windows.
pub const EXTENSIONS: [&str; 10] = [
    "json", "lock", "lockfile", "yaml", "xml", "jar", "txt", "toml", "mod", "resolved",
];

impl FileKind {
    /// `None` : le fichier est refusé. Windows ne distingue pas les majuscules.
    pub fn of(path: &Path) -> Option<Self> {
        // Un chemin qui n'est pas du texte ne pourrait pas être gardé dans la liste.
        path.to_str()?;
        let name = path.file_name()?.to_str()?;
        let mut names = NAMES.iter();
        if let Some((_, kind)) = names.find(|(known, _)| name.eq_ignore_ascii_case(known)) {
            return Some(*kind);
        }
        let is_jar = name.to_lowercase().ends_with(".jar");
        is_jar.then_some(Self::Jar)
    }

    /// Le seul nom sous lequel Trivy lit ce fichier. `None` : n'importe lequel.
    pub fn known_name(self) -> Option<&'static str> {
        let mut names = NAMES.iter();
        let (name, _) = names.find(|(_, kind)| *kind == self)?;
        Some(name)
    }
}
