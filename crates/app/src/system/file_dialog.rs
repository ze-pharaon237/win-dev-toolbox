//! La fenêtre de Windows pour choisir un fichier ou un dossier (RG-240, RG-242).

use std::path::{Path, PathBuf};

/// Attend mon choix : à appeler hors du fil de l'interface (RG-07). `None` si je l'annule.
/// `name` : le nom de la liste de fichiers. `extensions` : sans le point.
#[cfg(windows)]
pub fn pick_file(name: &str, extensions: &[&str]) -> Option<PathBuf> {
    rfd::FileDialog::new()
        .add_filter(name, extensions)
        .pick_file()
}

/// Linux ne sert qu'aux tests, qui ont leur propre fenêtre.
#[cfg(not(windows))]
pub fn pick_file(_name: &str, _extensions: &[&str]) -> Option<PathBuf> {
    None
}

/// Comme `pick_file`, pour un dossier. `start` : celui qui est ouvert au départ, s'il existe encore.
#[cfg(windows)]
pub fn pick_folder(start: Option<&Path>) -> Option<PathBuf> {
    let dialog = rfd::FileDialog::new();
    match start {
        Some(start) => dialog.set_directory(start),
        None => dialog,
    }
    .pick_folder()
}

#[cfg(not(windows))]
pub fn pick_folder(_start: Option<&Path>) -> Option<PathBuf> {
    None
}
