//! Télécharger une base seule, à ma demande (RG-280, RG-316 à RG-318).

use std::{fs, io, path::PathBuf, sync::Arc};

use serde_json::Value;

use super::{Base, Folders};
use crate::{
    core::worker::{Cancel, Cancelled},
    system::safe_file,
    tools::trivy::domain::scan::{
        FailedDownloads, Failure, Scanner, Stop, copy_failure, progress::Progress,
    },
};

#[cfg(test)]
#[path = "base_download_test.rs"]
mod base_download_test;

/// Bien avant toute base : Trivy la croit périmée, et prise depuis longtemps.
const LONG_AGO: &str = "2000-01-01T00:00:00Z";

pub struct BaseDownload {
    pub base: Base,
    /// RG-291 : ce qui doit rester libre, en octets.
    pub preserved_space: u64,
    pub progress: Arc<Progress>,
}

impl Scanner {
    pub fn download_base(
        &self,
        wanted: &BaseDownload,
        cancel: &Cancel,
    ) -> Result<Result<(), Failure>, Cancelled> {
        self.track(|| self.replace_base(wanted, cancel))
    }

    fn replace_base(&self, wanted: &BaseDownload, cancel: &Cancel) -> Result<(), Stop> {
        let base = wanted.base;
        let current = super::read(&self.folders, base).map_or(0, |installed| installed.bytes);
        self.check_space(wanted.preserved_space, &[(base, current)], 0)?;
        self.create_folders()?;
        // Jusqu'à la fin de cette fonction, même par « ? ».
        let outdated = Outdated::mark(&self.folders, base).map_err(|e| copy_failure(e.kind()))?;
        let mut failed = FailedDownloads::default();
        self.download(base, &mut failed, &wanted.progress, cancel)?;
        if let Some(failure) = failed.get(base) {
            return Err(failure.into());
        }
        // Trivy annonce un succès, mais n'a rien remplacé.
        if outdated.is_some_and(|outdated| outdated.is_untouched()) {
            return Err(Failure::NoBase(base).into());
        }
        Ok(())
    }
}

/// RG-316 : Trivy ne remplace pas une base encore valable. Ses dates sont donc changées, puis remises
/// en quittant `replace_base` si la base n'a pas été remplacée.
struct Outdated {
    metadata: PathBuf,
    temporary: PathBuf,
    original: String,
    changed: String,
}

impl Outdated {
    /// `None` si la base est absente : il n'y a rien à changer.
    fn mark(folders: &Folders, base: Base) -> io::Result<Option<Self>> {
        if super::read(folders, base).is_none() {
            return Ok(None);
        }
        let metadata = folders.metadata(base);
        let original = fs::read_to_string(&metadata)?;
        let mut values: Value = serde_json::from_str(&original)?;
        for date in ["NextUpdate", "DownloadedAt"] {
            values[date] = LONG_AGO.into();
        }
        let outdated = Self {
            temporary: folders.temporary.join("metadata.json"),
            changed: values.to_string(),
            original,
            metadata,
        };
        outdated.write(&outdated.changed)?;
        Ok(Some(outdated))
    }

    fn write(&self, text: &str) -> io::Result<()> {
        safe_file::replace(&self.temporary, &self.metadata, text.as_bytes())
    }

    fn is_untouched(&self) -> bool {
        fs::read_to_string(&self.metadata).is_ok_and(|text| text == self.changed)
    }
}

impl Drop for Outdated {
    fn drop(&mut self) {
        if self.is_untouched() {
            // Un échec est sans gravité : la base sert encore, mais elle est vue comme périmée.
            let _ = self.write(&self.original);
        }
    }
}
