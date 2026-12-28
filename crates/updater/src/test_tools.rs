//! Un faux GitHub et un dossier jetable, pour les tests.

use std::{
    cell::RefCell,
    collections::HashMap,
    env, fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU32, Ordering},
};

use sha2::{Digest as _, Sha256};
use update_protocol::Failure;

use crate::http::{Answer, Sink, Transport, Url};

pub const LATEST: &str =
    "https://api.github.com/repos/ze-pharaon237/win-dev-toolbox/releases/latest";
pub const SETUP_URL: &str = "https://github.com/ze-pharaon237/win-dev-toolbox/releases/download/v0.7.0/NgBlays-DevToolBox-0.7.0-setup.exe";
pub const FILES_URL: &str = "https://release-assets.githubusercontent.com/fake?token=fake";
pub const SETUP_CONTENT: &[u8] = b"fake setup";

pub enum Page {
    Content(Vec<u8>),
    Redirect(&'static str),
    Status(u16),
}

/// Une adresse absente répond comme une panne de réseau.
#[derive(Default)]
pub struct FakeGitHub {
    pages: HashMap<String, Page>,
    /// Les adresses demandées, dans l'ordre.
    pub asked: RefCell<Vec<String>>,
}

impl FakeGitHub {
    pub fn with(mut self, url: &str, page: Page) -> Self {
        self.pages.insert(url.to_owned(), page);
        self
    }

    /// Une version 0.7.0 publiée normalement.
    pub fn publishing_0_7_0() -> Self {
        Self::default()
            .with(LATEST, Page::Content(answer("v0.7.0", &digest_text())))
            .with(SETUP_URL, Page::Redirect(FILES_URL))
            .with(FILES_URL, Page::Content(SETUP_CONTENT.to_vec()))
    }
}

impl Transport for FakeGitHub {
    fn get(&self, url: &Url, sink: &mut Sink<'_>) -> Result<Answer, Failure> {
        let url = format!("https://{}{}", url.host(), url.path());
        let page = self.pages.get(&url);
        self.asked.borrow_mut().push(url);
        match page.ok_or(Failure::Network)? {
            Page::Content(bytes) => {
                // En plusieurs morceaux, comme le vrai réseau.
                bytes.chunks(4).try_for_each(sink)?;
                Ok(Answer::Done)
            }
            Page::Redirect(url) => Ok(Answer::Redirect((*url).to_owned())),
            Page::Status(code) => Ok(Answer::Status(*code)),
        }
    }
}

/// « sha256:… », comme dans la réponse de GitHub.
pub fn digest_text() -> String {
    let digest: [u8; 32] = Sha256::digest(SETUP_CONTENT).into();
    format!("sha256:{}", update_protocol::Digest(digest))
}

/// La forme de la vraie réponse, réduite à quelques champs.
pub fn answer(tag: &str, digest: &str) -> Vec<u8> {
    let version = tag.trim_start_matches('v');
    format!(
        r#"{{"tag_name": "{tag}", "draft": false, "assets": [
            {{"name": "NgBlays-DevToolBox-{version}.zip", "digest": "sha256:00"}},
            {{"name": "NgBlays-DevToolBox-{version}-setup.exe", "size": 10, "digest": "{digest}"}}
        ]}}"#
    )
    .into_bytes()
}

/// Un dossier vide, supprimé à la fin du test.
pub struct TestFolder(PathBuf);

impl TestFolder {
    pub fn new() -> Self {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let number = COUNT.fetch_add(1, Ordering::Relaxed);
        let name = format!("updater-test-{}-{number}", std::process::id());
        let path = env::temp_dir().join(name);
        fs::create_dir_all(&path).expect("test folder created");
        Self(path)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    pub fn write(&self, name: &str, content: &str) {
        let path = self.0.join(name);
        fs::create_dir_all(path.parent().expect("file in a folder")).expect("folder created");
        fs::write(path, content).expect("fake file written");
    }

    /// Le contenu d'un fichier, ou « absent ».
    pub fn read(&self, name: &str) -> String {
        fs::read_to_string(self.0.join(name)).unwrap_or_else(|_| "absent".to_owned())
    }
}

impl Drop for TestFolder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
