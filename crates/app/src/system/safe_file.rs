//! Remplacer un fichier sans jamais le laisser à moitié écrit (RG-37, RG-124).

use std::{
    ffi::OsString,
    fs::{self, File},
    io::{self, Write as _},
    path::Path,
    process,
};

#[cfg(test)]
#[path = "safe_file_test.rs"]
mod safe_file_test;

/// Écrit d'abord `temporary`, puis le renomme en `target` : après une coupure, l'ancienne version ou
/// la nouvelle est là, entière. Les deux sont dans le dossier de l'appli, donc sur le même disque.
pub fn replace(temporary: &Path, target: &Path, bytes: &[u8]) -> io::Result<()> {
    for path in [temporary, target] {
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
    }
    let mut file = File::create(temporary)?;
    let result = file.write_all(bytes).and_then(|()| file.sync_all());
    // Windows refuse parfois de renommer un fichier encore ouvert.
    drop(file);
    let result = result.and_then(|()| fs::rename(temporary, target));
    if result.is_err() {
        // Disque plein : un reste prendrait la place qui manque.
        let _ = fs::remove_file(temporary);
    }
    result
}

/// RG-276, RG-368 : un export, écrit à côté puis renommé. Après un échec, il ne reste rien, et un ancien
/// fichier du même nom est toujours entier.
pub fn export(file: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut temporary = file.file_name().map_or(OsString::new(), OsString::from);
    temporary.push(format!(".{}.tmp", process::id()));
    replace(&file.with_file_name(temporary), file, bytes)
}
