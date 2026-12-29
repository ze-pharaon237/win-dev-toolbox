use std::sync::atomic::{AtomicU32, Ordering};

use super::*;

/// Un dossier vide pour un test, supprimé à la fin.
pub struct TestFolder(PathBuf);

impl TestFolder {
    pub fn new() -> Self {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let number = COUNT.fetch_add(1, Ordering::Relaxed);
        let name = format!("devtoolbox-test-{}-{number}", std::process::id());
        let path = env::temp_dir().join(name);
        fs::create_dir_all(&path).expect("test folder created");
        Self(path)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    pub fn app_folder(&self) -> AppFolder {
        AppFolder::new(Some(self.0.clone()))
    }

    pub fn set_read_only(&self, read_only: bool) {
        let mut permissions = fs::metadata(&self.0)
            .expect("test folder exists")
            .permissions();
        permissions.set_readonly(read_only);
        fs::set_permissions(&self.0, permissions).expect("permissions changed");
    }

    /// Les noms de ce que contient le dossier, triés.
    pub fn names(&self) -> Vec<String> {
        let entries = fs::read_dir(&self.0).expect("readable test folder");
        let mut names: Vec<String> = entries
            .map(|entry| entry.expect("readable entry").file_name())
            .map(|name| name.to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }
}

impl Drop for TestFolder {
    fn drop(&mut self) {
        self.set_read_only(false);
        let _ = fs::remove_dir_all(&self.0);
    }
}

// RG-13, RG-41 : l'essai d'écriture ne laisse rien derrière lui.
#[test]
fn a_normal_folder_is_writable_and_stays_empty() {
    let test = TestFolder::new();
    assert_eq!(test.app_folder().writable_root(), Some(test.path()));
    assert!(test.names().is_empty());
}

// RG-41 : un dossier non modifiable est reconnu, et reste lisible.
#[test]
fn a_read_only_folder_is_detected() {
    let test = TestFolder::new();
    test.set_read_only(true);
    let folder = test.app_folder();
    assert_eq!(folder.root(), Some(test.path()));
    assert_eq!(folder.writable_root(), None);
}

#[test]
fn an_unknown_folder_is_not_writable() {
    assert_eq!(AppFolder::new(None).writable_root(), None);
}

// RG-295 : un dossier WSL ou partagé est reconnu, un disque de Windows ne l'est pas.
#[test]
fn a_network_folder_is_recognized() {
    for (path, expected) in [
        (r"\\wsl.localhost\Ubuntu\home\moi\dist", true),
        (r"\\wsl$\Ubuntu\home\moi\dist", true),
        (r"\\serveur\partage\appli", true),
        (r"\\?\UNC\serveur\partage\appli", true),
        (r"C:\Outils\appli", false),
        (r"\\?\C:\Outils\appli", false),
        (r"Z:\appli", false),
        ("", false),
    ] {
        assert_eq!(is_on_network(Path::new(path)), expected, "{path}");
    }
}
