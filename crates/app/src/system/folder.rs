//! Le dossier de l'appli, celui de l'exe. RG-13 : tout ce qu'elle écrit est dedans.

use std::{
    env,
    fs::{self, File},
    io,
    path::{Path, PathBuf},
};

#[cfg(test)]
#[path = "folder_test.rs"]
mod folder_test;

pub const SETTINGS_FILE: &str = "settings.toml";
pub const LOGS: &str = "logs";
/// Fichiers temporaires et travail pas encore gardé. Peut être supprimé, appli fermée (ADR 0016).
pub use update_protocol::CACHE;
/// Son nom jusqu'à la version 0.8.0.
pub const OLD_CACHE: &str = "cache";
/// Ce que les outils gardent d'une ouverture à l'autre (F-13).
pub const SESSION: &str = "session";

const WRITE_TEST_FILE: &str = ".write-test";

pub struct AppFolder {
    /// Vide si Windows ne dit pas où est l'exe : rien n'est alors ni lu ni écrit.
    root: Option<PathBuf>,
    writable: bool,
}

impl AppFolder {
    pub fn locate() -> Self {
        let exe = env::current_exe().ok();
        Self::new(exe.and_then(|exe| Some(exe.parent()?.to_owned())))
    }

    pub fn new(root: Option<PathBuf>) -> Self {
        let writable = root.as_deref().is_some_and(is_writable);
        Self { root, writable }
    }

    pub fn root(&self) -> Option<&Path> {
        self.root.as_deref()
    }

    /// RG-41 : vide si le dossier n'est pas modifiable. Tout ce qui écrit passe par ici.
    pub fn writable_root(&self) -> Option<&Path> {
        self.root().filter(|_| self.writable)
    }
}

/// Seul un essai le dit : les droits de Windows sont trop nombreux pour être devinés.
fn is_writable(root: &Path) -> bool {
    let file = root.join(WRITE_TEST_FILE);
    let created = File::create(&file).is_ok();
    // Sans gravité si la suppression échoue : le fichier est vide et resservira.
    let _ = fs::remove_file(&file);
    created
}

/// RG-295 : un dossier partagé ou WSL, comme `\\serveur\partage` ou `\\wsl.localhost\Ubuntu`. Un partage
/// qui a sa propre lettre n'en fait pas partie.
pub fn is_on_network(folder: &Path) -> bool {
    let folder = folder.to_string_lossy();
    match folder.strip_prefix(r"\\?\") {
        // La forme longue d'un chemin, avec ou sans disque.
        Some(long) => long.starts_with(r"UNC\"),
        None => folder.starts_with(r"\\"),
    }
}

/// Ouvre un dossier de l'appli dans l'Explorateur, créé au besoin.
pub fn open(folder: &Path) -> io::Result<()> {
    fs::create_dir_all(folder)?;
    show_in_explorer(folder)
}

/// RG-652 : ouvre un dossier qui n'est pas à l'appli. Absent, il n'est jamais créé. À appeler hors du fil
/// de l'interface : WSL peut mettre du temps à répondre (RG-07).
pub fn open_existing(folder: &Path) -> io::Result<()> {
    if !fs::metadata(folder)?.is_dir() {
        return Err(io::ErrorKind::NotADirectory.into());
    }
    show_in_explorer(folder)
}

#[cfg(windows)]
fn show_in_explorer(folder: &Path) -> io::Result<()> {
    use std::os::windows::process::CommandExt as _;

    // Chemin complet : un « explorer.exe » déposé ailleurs ne peut pas être lancé à sa place.
    let windows = env::var_os("SystemRoot").ok_or(io::ErrorKind::NotFound)?;
    let explorer = PathBuf::from(windows).join("explorer.exe");
    let mut command = std::process::Command::new(explorer);
    if folder.to_string_lossy().contains(',') {
        // L'Explorateur coupe le chemin à la virgule s'il n'est pas entre guillemets, et `arg` n'en met
        // que pour une espace. Un chemin de Windows ne contient jamais de guillemet.
        let mut quoted = std::ffi::OsString::from("\"");
        quoted.push(folder);
        quoted.push("\"");
        command.raw_arg(quoted);
    } else {
        command.arg(folder);
    }
    command.spawn().map(drop)
}

/// Linux ne sert qu'aux tests : rien ne s'ouvre.
#[cfg(not(windows))]
fn show_in_explorer(_folder: &Path) -> io::Result<()> {
    Ok(())
}
