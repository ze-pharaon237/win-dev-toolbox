//! Un vrai dossier temporaire, pour les tests qui lisent et écrivent.

use std::{
    env, fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU32, Ordering},
};

use crate::system::folder::AppFolder;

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
