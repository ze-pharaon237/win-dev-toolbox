//! Télécharge l'installeur et contrôle son empreinte (RG-51).

use std::{
    fs::{self, File},
    io::{self, Write as _},
    path::Path,
};

use sha2::{Digest as _, Sha256};
use update_protocol::{Digest, Failure};

use crate::{
    github::Release,
    http::{Fetched, Transport, fetch},
};

#[cfg(test)]
#[path = "download_test.rs"]
mod download_test;

/// Ce nom n'existe que pour un fichier dont l'empreinte est la bonne.
pub const SETUP: &str = "setup.exe";
const UNCHECKED: &str = "setup.part";
const MAX_SIZE: usize = 100 * 1024 * 1024;

/// Dans tous les cas d'échec, le fichier reçu est supprimé.
pub fn download(network: &dyn Transport, release: &Release, folder: &Path) -> Result<(), Failure> {
    prepare(folder).map_err(|_| Failure::Disk)?;
    let unchecked = folder.join(UNCHECKED);
    let result = receive(network, release, &unchecked)
        .and_then(|()| fs::rename(&unchecked, folder.join(SETUP)).map_err(|_| Failure::Disk));
    if result.is_err() {
        // Déjà en échec. Un fichier qui resterait n'est jamais lancé, et part au démarrage suivant.
        let _ = fs::remove_file(&unchecked);
    }
    result
}

/// Un dossier vide : rien ne reste d'un essai précédent.
fn prepare(folder: &Path) -> io::Result<()> {
    match fs::remove_dir_all(folder) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
        _ => {}
    }
    fs::create_dir_all(folder)
}

fn receive(network: &dyn Transport, release: &Release, path: &Path) -> Result<(), Failure> {
    let mut file = File::create(path).map_err(|_| Failure::Disk)?;
    let mut hasher = Sha256::new();
    let fetched = fetch(network, &release.url, MAX_SIZE, &mut |bytes| {
        hasher.update(bytes);
        file.write_all(bytes).map_err(|_| Failure::Disk)
    })?;
    if fetched == Fetched::NotFound || Digest(hasher.finalize().into()) != release.digest {
        return Err(Failure::Invalid);
    }
    file.sync_all().map_err(|_| Failure::Disk)
}

/// L'empreinte d'un fichier déjà sur le disque.
pub fn digest_of(path: &Path) -> io::Result<Digest> {
    Ok(Digest(Sha256::digest(fs::read(path)?).into()))
}
