//! Les fenêtres de Windows pour choisir un fichier, un dossier ou où écrire (RG-240, RG-242, RG-276).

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

/// Comme `pick_file`, pour un fichier à écrire. Windows demande lui-même s'il faut remplacer un fichier
/// existant. `proposed` : le nom proposé. `extension` : ajoutée si je l'oublie.
#[cfg(windows)]
pub fn pick_new_file(name: &str, extension: &str, proposed: &str) -> Option<PathBuf> {
    rfd::FileDialog::new()
        .add_filter(name, &[extension])
        .set_file_name(proposed)
        .save_file()
}

#[cfg(not(windows))]
pub fn pick_new_file(_name: &str, _extension: &str, _proposed: &str) -> Option<PathBuf> {
    None
}

/// Un nom à proposer, sans les caractères que Windows refuse.
pub fn allowed_name(name: &str) -> String {
    name.replace(
        |letter: char| letter.is_control() || r#"<>:"/\|?*"#.contains(letter),
        "-",
    )
}
