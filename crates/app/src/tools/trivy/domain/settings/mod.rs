//! Les réglages de l'outil (F-62, RG-290), dans la section `[tools.trivy]` de `settings.toml`.
//! Sans egui (RG-19).

use serde::{Deserialize, Serialize};

use super::{
    files::accepted_file::FileKind,
    results::{
        csv_export::{Column, Separator},
        library_groups::FixScope,
    },
};

#[cfg(test)]
#[path = "settings_test.rs"]
mod settings_test;

/// RG-291 : les choix proposés, en Go. `settings.toml` en accepte d'autres.
pub const FREE_SPACES: [u32; 3] = [5, 10, 20];
/// RG-291 : un choix écrit à la main ne descend pas plus bas.
const LEAST_FREE_SPACE: u32 = 5;
pub const GIGABYTE: u64 = 1024 * 1024 * 1024;

/// Quand mettre à jour une base périmée.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BaseUpdates {
    #[default]
    WithScan,
    ByHand,
}

/// RG-285 : les dépôts Maven publics, pour un `pom.xml`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MavenAccess {
    #[default]
    Ask,
    Allow,
    Never,
}

/// Ces noms sont ceux du fichier : ils ne changent plus.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TrivySettings {
    pub free_space_gb: u32,
    pub base_updates: BaseUpdates,
    pub maven_access: MavenAccess,
    /// RG-638 : celles de Node.js, et de certains fichiers de PHP et de Python.
    pub dev_dependencies: bool,
    /// RG-298 : celles d'un `gradle.lockfile`.
    pub gradle_test_dependencies: bool,
    /// RG-309
    pub proposed_version: FixScope,
    /// RG-67
    pub notifications: bool,
    /// RG-274 : celles du dernier export.
    pub export_columns: Vec<Column>,
    /// RG-308
    pub export_separator: Separator,
}

impl Default for TrivySettings {
    fn default() -> Self {
        Self {
            free_space_gb: LEAST_FREE_SPACE,
            base_updates: BaseUpdates::default(),
            maven_access: MavenAccess::default(),
            dev_dependencies: true,
            gradle_test_dependencies: true,
            proposed_version: FixScope::default(),
            notifications: true,
            export_columns: Column::DEFAULT.to_vec(),
            export_separator: Separator::default(),
        }
    }
}

impl TrivySettings {
    /// RG-290, RG-298, RG-638 : Trivy n'a qu'une option pour tous les fichiers.
    pub fn includes_dev_dependencies(&self, kind: FileKind) -> bool {
        match kind {
            FileKind::PackageLock
            | FileKind::PnpmLock
            | FileKind::BunLock
            | FileKind::ComposerLock
            | FileKind::UvLock
            // RG-648 : Trivy les ignore toujours. Le réglage dit seulement s'il faut le signaler.
            | FileKind::PipfileLock => self.dev_dependencies,
            FileKind::GradleLock => self.gradle_test_dependencies,
            // L'option ne change rien pour eux.
            FileKind::Pom | FileKind::Jar => false,
            // Rien ne dit à coup sûr lesquelles servent au développement : aucune n'est écartée.
            FileKind::YarnLock
            | FileKind::GoMod
            | FileKind::CargoLock
            | FileKind::PubspecLock
            | FileKind::PackageResolved
            | FileKind::PodfileLock
            | FileKind::JuliaManifest
            | FileKind::Requirements
            | FileKind::PoetryLock
            | FileKind::Pylock => true,
        }
    }

    /// RG-291 : ce qui doit rester libre, en octets.
    pub fn free_space(&self) -> u64 {
        u64::from(self.free_space_gb.max(LEAST_FREE_SPACE)) * GIGABYTE
    }
}
