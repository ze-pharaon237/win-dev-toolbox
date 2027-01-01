//! Un faux fichier déposé dans la fenêtre, dont seul le chemin compte.

use std::path::{Path, PathBuf};

use eframe::egui::DroppedFile;

#[derive(Debug)]
pub struct FakeDrop(pub PathBuf);

impl DroppedFile for FakeDrop {
    fn path(&self) -> &Path {
        &self.0
    }
    fn bytes(&self) -> Result<Vec<u8>, String> {
        Err("never read".to_owned())
    }
}
