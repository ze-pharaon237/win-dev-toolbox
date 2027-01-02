use std::{
    collections::BTreeMap,
    io::Write as _,
    panic::{self, AssertUnwindSafe},
    time::{SystemTime, UNIX_EPOCH},
};

use super::{
    super::{
        backup::backup_test::{about, back_up, owners, password, put, sealed},
        backup_file::Writer,
    },
    *,
};
use crate::test_bench::TestFolder;

/// Tous les fichiers du dossier, sans `.restore/`.
fn files(root: &Path) -> BTreeMap<String, String> {
    fn walk(root: &Path, folder: &Path, found: &mut BTreeMap<String, String>) {
        for entry in fs::read_dir(folder).expect("a folder").flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(root, &path, found);
            } else {
                let name = path.strip_prefix(root).expect("inside").to_string_lossy();
                let text = fs::read(&path).expect("a file");
                let text = String::from_utf8_lossy(&text).into_owned();
                found.insert(name.into_owned(), text);
            }
        }
    }
    let mut found = BTreeMap::new();
    walk(root, root, &mut found);
    found.retain(|name, _| !name.starts_with(FOLDER));
    found
}

fn prepare_from(target: &Path, root: &Path, text: Option<&str>) -> Result<(), Stop> {
    let mut backup = Backup::open(target, about().app)?;
    let secret = text.map(password);
    let work = (&Cancel::default(), &Progress::default());
    prepare(&mut backup, secret.as_deref(), root, &owners(None), work)
}

/// D'anciennes données, et une sauvegarde d'autres données prête à les remplacer.
fn ready() -> (TestFolder, TestFolder) {
    let (source, folder) = (TestFolder::new(), TestFolder::new());
    put(source.path(), "settings.toml", "nouveaux = 1");
    put(source.path(), "session/fake/1.txt", "nouveau");
    put(source.path(), "session/fake/sous/2.sealed", &sealed("neuf"));
    let target = source.path().join("a.ngbbackup");
    back_up(source.path(), &target, Some(password("faux")), true).expect("a backup");
    let root = folder.path();
    put(root, "settings.toml", "anciens = 1");
    put(root, "session/fake/1.txt", "ancien");
    put(root, "session/vieux.txt", "ancien");
    put(root, ".cache/fake/index", "ancien");
    put(root, ".cache/trivy/db", "base");
    prepare_from(&target, root, Some("faux")).expect("ready");
    (source, folder)
}

fn expected_after() -> BTreeMap<String, String> {
    [
        ("settings.toml", "nouveaux = 1".to_owned()),
        ("session/fake/1.txt", "nouveau".to_owned()),
        ("session/fake/sous/2.sealed", sealed("neuf")),
        (".cache/trivy/db", "base".to_owned()),
    ]
    .into_iter()
    .map(|(name, text)| (name.to_owned(), text))
    .collect()
}

// RG-774 à RG-776 : rien ne change avant le lancement suivant, puis tout est remplacé. Les bases de Trivy
// restent.
#[test]
fn everything_is_replaced_at_the_next_start() {
    let (_source, folder) = ready();
    let root = folder.path();
    assert_eq!(files(root)["session/fake/1.txt"], "ancien");
    clean(root);
    assert_eq!(finish(root), Ending::Restored);
    assert_eq!(files(root), expected_after());
    assert_eq!(finish(root), Ending::Nothing);
    clean(root);
    assert!(!root.join(FOLDER).exists());
}

// RG-776 : chiffré de nouveau avant d'être écrit, et « Déchiffrer » en fait un fichier ordinaire.
#[test]
fn encrypted_content_follows_my_choice() {
    let (source, folder) = (TestFolder::new(), TestFolder::new());
    put(source.path(), "session/fake/1.sealed", &sealed("repère"));
    let target = source.path().join("a.ngbbackup");
    for (keeps, text) in [(true, sealed("repère")), (false, "repère".to_owned())] {
        back_up(source.path(), &target, Some(password("faux")), keeps).expect("a backup");
        prepare_from(&target, folder.path(), Some("faux")).expect("ready");
        let prepared = folder.path().join(".restore/new/session/fake/1.sealed");
        assert_eq!(fs::read_to_string(prepared).expect("a file"), text);
    }
}

// RG-773 : refusée, elle ne laisse rien et ne change rien.
#[test]
fn a_refused_backup_changes_nothing() {
    let (source, folder) = (TestFolder::new(), TestFolder::new());
    let root = folder.path();
    put(root, "session/fake/1.txt", "ancien");
    let before = files(root);
    put(source.path(), "session/fake/1.sealed", &sealed("refusé"));
    let target = source.path().join("a.ngbbackup");
    back_up(source.path(), &target, Some(password("faux")), true).expect("a backup");
    let refused = |text, failure: Failure| {
        assert_eq!(prepare_from(&target, root, text), Err(failure.into()));
        assert!(!root.join(FOLDER).exists());
        assert_eq!(files(root), before);
    };
    refused(Some("autre"), Failure::WrongPassword);
    // Windows refuse de chiffrer ce texte.
    refused(Some("faux"), Failure::NotEncrypted);
    fs::write(&target, "autre fichier").expect("written");
    refused(None, Failure::NotABackup);
}

// RG-773 : un chemin piégé, même dans une sauvegarde bien écrite.
#[test]
fn a_file_never_leaves_the_app_folder() {
    let (source, folder) = (TestFolder::new(), TestFolder::new());
    let target = source.path().join("a.ngbbackup");
    let refused = |names: &[&str], failure: Failure| {
        let file = File::create(&target).expect("created");
        let mut writer = Writer::new(file, about(), 0, None).expect("a header");
        for name in names {
            let entry = Entry {
                name: (*name).to_owned(),
                modified: UNIX_EPOCH,
                size: 1,
                is_sealed: false,
            };
            let work = (&Cancel::default(), &Progress::default());
            let added = writer.add(&entry, &mut &b"x"[..], work.0, work.1);
            added.expect("written");
        }
        writer
            .finish()
            .and_then(|mut file| file.flush())
            .expect("written");
        let result = prepare_from(&target, folder.path(), None);
        assert_eq!(result, Err(failure.into()), "{names:?}");
    };
    for name in [
        "../a",
        "session/../../a",
        "session/./a",
        "session//a",
        "session/",
        "session",
        "/etc/a",
        "C:/a",
        "session/C:a",
        "session\\..\\a",
        "session/a\\..\\..\\b",
        "session/a.",
        "session/a ",
        "session/a\0",
        "sessions/a",
        "trivy.exe",
        "settings.toml/a",
        "",
    ] {
        refused(&[name], Failure::Outside);
    }
    refused(&["session/a", "session/a"], Failure::Damaged);
    assert!(files(folder.path()).is_empty());
}

// RG-775 : coupé à chaque étape, le lancement suivant termine.
#[test]
fn a_cut_is_finished_at_the_next_start() {
    for count in 0..6 {
        let (_source, folder) = ready();
        let root = folder.path();
        let mut left = count;
        let mut rename = |from: &Path, to: &Path| {
            assert!(left > 0, "power cut");
            left -= 1;
            fs::rename(from, to)
        };
        let run = AssertUnwindSafe(|| finish_with(root, &mut rename));
        let is_cut = panic::catch_unwind(run).is_err();
        assert_eq!(is_cut, count < 5, "{count}");
        let ending = if is_cut {
            finish(root)
        } else {
            Ending::Restored
        };
        assert_eq!((ending, files(root)), (Ending::Restored, expected_after()));
    }
}

// RG-775 : un fichier reste bloqué. Les anciennes données reviennent, entières.
#[test]
fn a_failure_puts_the_old_data_back() {
    for failing in 0..5 {
        let (_source, folder) = ready();
        let root = folder.path();
        let before = files(root);
        let mut number = 0;
        let mut rename = |from: &Path, to: &Path| {
            number += 1;
            if number == failing + 1 {
                return Err(io::ErrorKind::PermissionDenied.into());
            }
            fs::rename(from, to)
        };
        assert_eq!(finish_with(root, &mut rename), Ending::PutBack);
        assert_eq!(files(root), before, "{failing}");
        assert_eq!(finish(root), Ending::Nothing);
    }
}

// RG-775 : ni l'un ni l'autre n'est possible. L'appli ne doit pas s'ouvrir, et le lancement d'après réessaie.
#[test]
fn a_stuck_restoration_is_tried_again() {
    let (_source, folder) = ready();
    let root = folder.path();
    let mut number = 0;
    let mut rename = |from: &Path, to: &Path| {
        number += 1;
        if number > 1 {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        fs::rename(from, to)
    };
    assert_eq!(finish_with(root, &mut rename), Ending::Stuck);
    clean(root);
    assert_eq!(finish(root), Ending::Restored);
    assert_eq!(files(root), expected_after());
}

// RG-767 : la liste des notes garde ses dates.
#[test]
fn the_dates_come_back() {
    let (source, folder) = (TestFolder::new(), TestFolder::new());
    put(source.path(), "session/fake/1.txt", "a");
    let path = source.path().join("session/fake/1.txt");
    let date = SystemTime::now() - Duration::new(86_400 * 30, 0);
    let file = File::options().write(true).open(&path).expect("a file");
    file.set_modified(date).expect("dated");
    drop(file);
    let date = fs::metadata(&path).and_then(|it| it.modified());
    let target = source.path().join("a.ngbbackup");
    back_up(source.path(), &target, None, true).expect("a backup");
    prepare_from(&target, folder.path(), None).expect("ready");
    assert_eq!(finish(folder.path()), Ending::Restored);
    let restored = fs::metadata(folder.path().join("session/fake/1.txt"));
    let restored = restored.and_then(|it| it.modified());
    assert_eq!(restored.expect("a date"), date.expect("a date"));
}
