//! Un dossier d'appli avec un faux Trivy, pour les tests de l'outil.

use std::{
    fs,
    path::{Path, PathBuf},
    thread,
    time::Duration,
};

use chrono::{TimeDelta, Utc};

use super::domain::bases::{Base, Folders, bases_test};
use crate::system::folder::folder_test::TestFolder;

const SCRIPT: &str = "src/tools/trivy/test_trivy/fake_trivy.sh";
pub const VULNERABLE: &str = include_str!("test_trivy/npm.json");
pub const CLEAN: &str = include_str!("test_trivy/clean.json");
pub const DAMAGED: &str = include_str!("test_trivy/damaged.json");
/// Le début d'un vrai téléchargement, puis ce que dit Trivy sans réseau.
pub const DOWNLOAD: &str = include_str!("test_trivy/db.err");
pub const NO_NETWORK: &str =
    "2026-12-29T14:04:39Z\tFATAL\tFatal error\trun error: network is unreachable\n";
/// Ce que dit Trivy lancé depuis un dossier WSL : la base arrive, puis il ne la retrouve pas.
pub const INSTALL_FAILED: &str = "149.44 MiB / 149.44 MiB [------] 100.00% 80 MiB p/s 2s\n\
    2026-12-29T15:42:28+01:00\tFATAL\tFatal error\trun error: init error: DB error: failed to download \
    vulnerability DB: Stat : The system cannot find the path specified.\n";

pub struct FakeTrivy {
    pub test: TestFolder,
}

impl FakeTrivy {
    /// Les deux bases sont installées et à jour, et le fichier scanné est sain.
    pub fn new() -> Self {
        let fake = Self {
            test: TestFolder::new(),
        };
        link_script(&fake.program());
        prepare(fake.test.path());
        for base in Base::ALL {
            fake.install(base, 24);
        }
        fake.answer("scan.json", CLEAN);
        fake
    }

    pub fn program(&self) -> PathBuf {
        self.test.path().join("trivy.exe")
    }

    pub fn folders(&self) -> Folders {
        Folders::new(self.test.path().join(".cache/trivy"))
    }

    /// `next_update` : dans combien d'heures la base sera périmée.
    pub fn install(&self, base: Base, next_update: i64) {
        bases_test::install(&self.folders(), base, next_update);
    }

    pub fn uninstall(&self, base: Base) {
        fs::remove_dir_all(self.folders().base(base)).expect("base removed");
    }

    /// Ce que répond le faux Trivy : « scan.json », « db.err », « db.exit », « scan.wait »…
    pub fn answer(&self, name: &str, content: &str) {
        fs::write(self.test.path().join("fake").join(name), content).expect("answer written");
    }

    pub fn forget(&self, name: &str) {
        fs::remove_file(self.test.path().join("fake").join(name)).expect("answer removed");
    }

    /// Ce que le faux Trivy a noté, vide s'il n'a rien reçu.
    pub fn noted(&self, name: &str) -> String {
        let path = self.test.path().join("fake").join(name);
        fs::read_to_string(path).unwrap_or_default()
    }

    /// L'action de chaque lancement : « db », « java-db » ou « scan ».
    pub fn steps(&self) -> Vec<&'static str> {
        let calls = self.noted("calls");
        let step = |call: &str| {
            if call.contains("--download-db-only") {
                "db"
            } else if call.contains("--download-java-db-only") {
                "java-db"
            } else {
                "scan"
            }
        };
        calls.lines().map(step).collect()
    }

    /// Attend que le faux Trivy en soit à cette étape.
    pub fn wait_for(&self, step: &str) {
        let started = self
            .test
            .path()
            .join("fake")
            .join(format!("{step}.started"));
        for _ in 0..5000 {
            if started.exists() {
                return;
            }
            thread::sleep(Duration::from_millis(1));
        }
        panic!("the fake Trivy never reached {step}");
    }

    /// Un fichier d'un faux projet.
    pub fn project_file(&self, name: &str, content: &str) -> PathBuf {
        let path = self.test.path().join("projet").join(name);
        fs::create_dir_all(path.parent().expect("a folder")).expect("folder created");
        fs::write(&path, content).expect("file written");
        path
    }

    /// Ce qui reste dans le dossier de Trivy.
    pub fn left(&self) -> Vec<String> {
        let entries = fs::read_dir(self.folders().cache).expect("readable folder");
        let mut names: Vec<_> = entries
            .map(|entry| entry.expect("readable entry").file_name())
            .map(|name| name.to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }
}

/// Le dossier « fake/ », avec la date d'une base qui vient d'être téléchargée.
pub fn prepare(root: &Path) {
    let folder = root.join("fake");
    fs::create_dir_all(&folder).expect("folder created");
    let time = |hours| (Utc::now() + TimeDelta::hours(hours)).to_rfc3339();
    let metadata = format!(
        "{{\"Version\":2,\"NextUpdate\":\"{}\",\"UpdatedAt\":\"{}\",\"DownloadedAt\":\"{}\"}}",
        time(24),
        time(0),
        time(0),
    );
    fs::write(folder.join("metadata.json"), metadata).expect("metadata written");
}

fn script() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(SCRIPT)
}

/// Un lien, et non une copie : Linux refuse parfois de lancer un fichier qui vient d'être écrit, quand
/// plusieurs tests lancent des programmes en même temps.
#[cfg(unix)]
fn link_script(program: &Path) {
    std::os::unix::fs::symlink(script(), program).expect("fake Trivy linked");
}

/// Pour le parcours observé : créer un lien vers le code y serait une écriture ailleurs.
pub fn copy_script(program: &Path) {
    // La copie garde le droit d'être lancée.
    fs::copy(script(), program).expect("fake Trivy copied");
}

/// Les tests sont compilés pour Windows, mais ne tournent que sous Linux.
#[cfg(not(unix))]
fn link_script(program: &Path) {
    copy_script(program);
}
