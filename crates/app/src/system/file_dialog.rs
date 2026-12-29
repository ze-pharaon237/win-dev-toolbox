//! La fenêtre de Windows pour choisir un fichier (RG-240).

use std::path::PathBuf;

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
