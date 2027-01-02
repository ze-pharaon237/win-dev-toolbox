use super::{
    super::{backup_file::Backup, kept_files::TakenOut},
    *,
};
use crate::{core::worker::cancelled, test_bench::TestFolder};

const MARKER: &str = "faux-texte-repere";

/// Un faux outil : ses fichiers `.sealed` contiennent « secret: » puis le texte à l'envers.
pub struct FakeOwner {
    pub method: Option<Method>,
}

pub fn sealed(text: &str) -> String {
    let hidden: String = text.chars().rev().collect();
    format!("secret:{hidden}")
}

impl KeptFiles for FakeOwner {
    fn owns(&self, name: &str) -> bool {
        name.starts_with("session/fake/")
    }
    fn is_note(&self, name: &str) -> bool {
        self.owns(name)
    }
    fn sealing(&self, name: &str, _path: &Path) -> Option<Sealing> {
        name.ends_with(".sealed").then_some(Sealing {
            method: self.method,
        })
    }
    fn take_out(
        &self,
        name: &str,
        path: &Path,
        keeps_encryption: bool,
    ) -> io::Result<Option<TakenOut>> {
        if !name.ends_with(".sealed") {
            return Ok(None);
        }
        let hidden = fs::read_to_string(path)?;
        let hidden = hidden.strip_prefix("secret:").unwrap_or_default();
        let clear: String = hidden.chars().rev().collect();
        Ok(Some(TakenOut {
            content: clear.into_bytes(),
            is_sealed: keeps_encryption,
        }))
    }
    fn put_back(&self, _name: &str, content: Vec<u8>) -> Option<Vec<u8>> {
        let clear = String::from_utf8(content).ok()?;
        (clear != "refusé").then(|| sealed(&clear).into_bytes())
    }
    fn old_caches(&self) -> &'static [&'static str] {
        &[".cache/fake"]
    }
}

pub fn owners(method: Option<Method>) -> Vec<Arc<dyn KeptFiles>> {
    vec![Arc::new(FakeOwner { method })]
}

pub fn put(root: &Path, name: &str, text: &str) {
    let path = root.join(name);
    fs::create_dir_all(path.parent().expect("a parent")).expect("created");
    fs::write(path, text).expect("written");
}

pub fn about() -> About {
    About {
        app: "0.44.0".parse().expect("a version"),
        date: chrono::NaiveDate::from_ymd_opt(2027, 1, 2)
            .and_then(|day| day.and_hms_opt(17, 45, 0))
            .expect("a date"),
    }
}

pub fn password(text: &str) -> Arc<Secret> {
    let mut secret = Secret::default();
    secret.push(text);
    Arc::new(secret)
}

/// Sauvegarde ce dossier, avec ou sans mot de passe.
pub fn back_up(
    root: &Path,
    target: &Path,
    password: Option<Arc<Secret>>,
    keeps_encryption: bool,
) -> Result<(), Stop> {
    let owners = owners(None);
    let cancel = Cancel::default();
    let survey = survey(root, &owners, &cancel)?;
    let choices = Choices {
        password,
        keeps_encryption,
    };
    let work = (&cancel, &Progress::default());
    write(target, &survey, &choices, about(), &owners, work)
}

fn names(folder: &Path) -> Vec<String> {
    let entries = fs::read_dir(folder).expect("a folder").flatten();
    let names = entries.map(|entry| entry.file_name().to_string_lossy().into_owned());
    names.collect()
}

// RG-767, RG-768 : les réglages et `session/`, et rien d'autre.
#[test]
fn only_the_data_is_in_the_backup() {
    let (folder, out) = (TestFolder::new(), TestFolder::new());
    let root = folder.path();
    for name in [
        "settings.toml",
        "session/fake/1.txt",
        "session/themes/nuit.toml",
    ] {
        put(root, name, "gardé");
    }
    for name in [
        ".cache/trivy/db",
        "logs/2027-01-02.log",
        "trivy.exe",
        "autre.txt",
    ] {
        put(root, name, MARKER);
    }
    let found = survey(root, &owners(None), &Cancel::default()).expect("a survey");
    let found_names: Vec<_> = found.files.iter().map(|file| file.name.as_str()).collect();
    let expected = [
        "settings.toml",
        "session/fake/1.txt",
        "session/themes/nuit.toml",
    ];
    assert_eq!(
        (found_names, found.notes, found.sealed()),
        (expected.into(), 1, 0)
    );
    let target = out.path().join("a.ngbbackup");
    assert_eq!(back_up(root, &target, None, true), Ok(()));
    let bytes = fs::read(&target).expect("a backup");
    assert!(!String::from_utf8_lossy(&bytes).contains(MARKER));
}

// RG-770 : du contenu chiffré n'est jamais dans une sauvegarde sans mot de passe, même à déchiffrer.
#[test]
fn encrypted_content_needs_a_password() {
    let (folder, out) = (TestFolder::new(), TestFolder::new());
    put(folder.path(), "session/fake/1.sealed", &sealed(MARKER));
    let target = out.path().join("a.ngbbackup");
    for keeps in [true, false] {
        let refused = back_up(folder.path(), &target, None, keeps);
        assert_eq!(refused, Err(Failure::NeedsPassword.into()));
        assert!(names(out.path()).is_empty());
        let done = back_up(folder.path(), &target, Some(password("faux")), keeps);
        assert_eq!(done, Ok(()));
        let bytes = fs::read(&target).expect("a backup");
        assert!(!String::from_utf8_lossy(&bytes).contains(MARKER));
        fs::remove_file(&target).expect("removed");
    }
}

// RG-771 : Windows Hello d'abord, et rien si aucune note ne demande à me reconnaître.
#[test]
fn the_survey_knows_how_to_recognize_me() {
    let folder = TestFolder::new();
    put(folder.path(), "session/fake/1.sealed", &sealed("a"));
    for method in [None, Some(Method::Hello), Some(Method::Password)] {
        let found = survey(folder.path(), &owners(method), &Cancel::default());
        assert_eq!(found.expect("a survey").method(), method);
    }
}

// RG-772 : annulée ou en échec, elle ne laisse rien, et l'ancien fichier du même nom est entier.
#[test]
fn nothing_is_left_after_a_failure() {
    let (folder, out) = (TestFolder::new(), TestFolder::new());
    put(folder.path(), "session/fake/1.txt", MARKER);
    let target = out.path().join("a.ngbbackup");
    fs::write(&target, "ancienne").expect("written");
    let owners = owners(None);
    let found = survey(folder.path(), &owners, &Cancel::default()).expect("a survey");
    let choices = Choices {
        password: None,
        keeps_encryption: true,
    };
    let progress = Progress::default();
    let work = (&cancelled(), &progress);
    let stopped = write(&target, &found, &choices, about(), &owners, work);
    assert_eq!(stopped, Err(Stop::Cancelled));
    // Un fichier a disparu depuis le relevé.
    fs::remove_file(folder.path().join("session/fake/1.txt")).expect("removed");
    let work = (&Cancel::default(), &progress);
    let stopped = write(&target, &found, &choices, about(), &owners, work);
    assert_eq!(stopped, Err(Failure::Other.into()));
    assert_eq!(names(out.path()), ["a.ngbbackup"]);
    assert_eq!(fs::read_to_string(&target).expect("a file"), "ancienne");
    assert!(Backup::open(&target, about().app).is_err());
}
