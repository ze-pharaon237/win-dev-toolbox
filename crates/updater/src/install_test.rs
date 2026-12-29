use sha2::{Digest as _, Sha256};

use super::*;
use crate::test_tools::{SETUP_CONTENT, TestFolder};

/// Assez long pour un disque lent, assez court pour un test.
const SHORT: Duration = Duration::from_millis(300);

/// Tout ce que l'installeur remplace. RG-261 : Trivy en fait partie.
const PROGRAMS: [&str; 6] = [
    APP_EXE,
    UPDATER_EXE,
    "uninstall.exe",
    "LICENSE.txt",
    "trivy.exe",
    "LICENSE-trivy.txt",
];

fn digest() -> Digest {
    Digest(Sha256::digest(SETUP_CONTENT).into())
}

/// Une copie installée en version « old », et un installeur téléchargé.
fn installed() -> TestFolder {
    let test = TestFolder::new();
    for name in PROGRAMS {
        test.write(name, "old");
    }
    test.write("settings.toml", "kept");
    let content = String::from_utf8_lossy(SETUP_CONTENT);
    test.write(".cache/update/setup.exe", &content);
    test
}

fn programs(test: &TestFolder) -> [String; 6] {
    PROGRAMS.map(|name| test.read(name))
}

// RG-52 : les programmes sont remplacés, les réglages restent.
#[test]
fn a_successful_setup_replaces_the_programs() {
    let test = installed();
    let result = install(test.path(), digest(), SHORT, |setup, root| {
        assert_eq!(setup, test.path().join(".cache/update/setup.exe"));
        assert_eq!(root, test.path());
        // La place de updater.exe est libre : Windows refuserait de l'écraser.
        assert_eq!(test.read(UPDATER_EXE), "absent");
        for name in PROGRAMS {
            test.write(name, "new");
        }
        true
    });
    assert_eq!(result, Ok(()));
    assert_eq!(programs(&test), ["new"; 6]);
    assert_eq!(test.read("settings.toml"), "kept");
}

// RG-52 : un installeur qui échoue à mi-chemin, ou qui oublie un fichier, est annulé.
#[test]
fn a_failed_setup_is_rolled_back() {
    let test = installed();
    let result = install(test.path(), digest(), SHORT, |_, _| {
        for name in [APP_EXE, UPDATER_EXE, "uninstall.exe", "trivy.exe"] {
            test.write(name, "half written");
        }
        false
    });
    assert_eq!(result, Err(Failed));
    assert_eq!(programs(&test), ["old"; 6]);

    let test = installed();
    let result = install(test.path(), digest(), SHORT, |_, root| {
        fs::remove_file(root.join(APP_EXE)).is_ok()
    });
    assert_eq!(result, Err(Failed));
    assert_eq!(programs(&test), ["old"; 6]);
    assert_eq!(test.read("settings.toml"), "kept");
}

// RG-48 : une copie .zip n'a pas de désinstalleur, et n'en reçoit pas au retour en arrière.
#[test]
fn a_zip_copy_is_restored_without_an_uninstaller() {
    let test = installed();
    fs::remove_file(test.path().join("uninstall.exe")).expect("fake file removed");
    let result = install(test.path(), digest(), SHORT, |_, _| false);
    assert_eq!(result, Err(Failed));
    assert_eq!(
        programs(&test),
        ["old", "old", "absent", "old", "old", "old"]
    );
}

// RG-51 : un fichier changé après le téléchargement n'est jamais lancé.
#[test]
fn a_changed_setup_is_never_run() {
    let test = installed();
    test.write(".cache/update/setup.exe", "changed");
    let result = install(test.path(), digest(), SHORT, |_, _| panic!("must not run"));
    assert_eq!(result, Err(Failed));
    assert_eq!(programs(&test), ["old"; 6]);
}

// RG-52 : si l'appli ne se ferme pas, rien n'est touché.
#[test]
fn nothing_changes_while_the_app_is_open() {
    let test = installed();
    // Un dossier ne s'ouvre pas en écriture, comme un exe qui tourne sous Windows.
    fs::remove_file(test.path().join(APP_EXE)).expect("fake file removed");
    fs::create_dir(test.path().join(APP_EXE)).expect("fake locked file");
    let result = install(test.path(), digest(), SHORT, |_, _| panic!("must not run"));
    assert_eq!(result, Err(Failed));
    assert_eq!(test.read(UPDATER_EXE), "old");
}

#[test]
fn retry_stops_at_the_first_success() {
    let mut attempts = 0;
    let result = retry(PATIENCE, || {
        attempts += 1;
        if attempts < 3 {
            Err(io::ErrorKind::PermissionDenied.into())
        } else {
            Ok(attempts)
        }
    });
    assert_eq!(result.ok(), Some(3));
}
