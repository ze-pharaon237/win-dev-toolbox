use super::*;
use crate::{core::worker, test_bench::TestFolder};

fn write(root: &Path, names: &[&str]) {
    for name in names {
        let path = root.join(name);
        fs::create_dir_all(path.parent().expect("a folder")).expect("folder created");
        fs::write(path, "").expect("file written");
    }
}

fn found(root: &Path) -> Found {
    let found = search(root, &[], &CurrentFolder::default(), &Cancel::default());
    found.expect("not cancelled").expect("readable")
}

fn names(root: &Path) -> Vec<String> {
    let found = found(root);
    let files = found.files.iter();
    files
        .map(|(file, _)| file.strip_prefix(root).expect("inside").display())
        .map(|name| name.to_string())
        .collect()
}

// RG-242, RG-243, RG-643 : tous les dossiers ignorés, `build` et `target`.
#[test]
fn only_the_files_of_the_project_are_found() {
    let test = TestFolder::new();
    let expected = [
        "api/build/libs/api.jar",
        "api/gradle.lockfile",
        "batch/pom.xml",
        "batch/target/batch.jar",
        "front/package-lock.json",
        "front/yarn.lock",
        "outils/Cargo.lock",
        "outils/go.mod",
        "outils/requirements.txt",
    ];
    write(test.path(), &expected);
    write(
        test.path(),
        &[
            "front/node_modules/a/package-lock.json",
            ".git/pom.xml",
            "api/.gradle/a.jar",
            "api/gradle/wrapper/gradle-wrapper.jar",
            "api/.vscode/pom.xml",
            "api/src/test/resources/pom.xml",
            "api/build/a.jar",
            "api/build/tmp/a.jar",
            "batch/target/classes/a.jar",
            "batch/target/lib/a.jar",
            // RG-643
            "outils/vendor/a/go.mod",
            "api/.cache/gomod/exemple.com/a@v1.0.0/go.mod",
            "outils/.venv/requirements.txt",
            "outils/venv/requirements.txt",
            "outils/.build/Package.resolved",
            "outils/Pods/Podfile.lock",
            "outils/.dart_tool/pubspec.lock",
        ],
    );
    assert_eq!(names(test.path()), expected);
}

// Un dossier ignoré que je choisis moi-même est parcouru.
#[test]
fn a_chosen_folder_is_always_searched() {
    let test = TestFolder::new();
    let source = test.path().join("src");
    write(&source, &["pom.xml"]);
    assert_eq!(names(&source), ["pom.xml"]);
}

// RG-244 : un lien en boucle, un lien vers un fichier, et un dossier illisible.
#[cfg(unix)]
#[test]
fn links_and_unreadable_folders_do_not_stop_the_search() {
    use std::os::unix::fs::{PermissionsExt as _, symlink};
    let test = TestFolder::new();
    write(test.path(), &["a/pom.xml", "ferme/pom.xml"]);
    symlink(test.path(), test.path().join("a/boucle")).expect("linked");
    symlink(test.path().join("a/pom.xml"), test.path().join("pom.xml")).expect("linked");
    symlink("absent", test.path().join("a/perdu.jar")).expect("linked");
    let closed = test.path().join("ferme");
    let allow = |mode| {
        fs::set_permissions(&closed, fs::Permissions::from_mode(mode)).expect("allowed");
    };
    allow(0o000);
    let result = found(test.path());
    allow(0o755);
    assert_eq!(result.files.len(), 2);
    assert_eq!(result.unreadable, 1);
}

#[test]
fn an_absent_folder_is_an_error() {
    let test = TestFolder::new();
    let absent = test.path().join("absent");
    let result = search(&absent, &[], &CurrentFolder::default(), &Cancel::default());
    assert!(matches!(result, Ok(Err(_))));
}

// RG-245
#[test]
fn a_search_shows_its_folder_and_can_be_cancelled() {
    let test = TestFolder::new();
    let current = CurrentFolder::default();
    let result = search(test.path(), &[], &current, &Cancel::default());
    assert!(result.is_ok());
    assert_eq!(current.get(), test.path());
    let result = search(test.path(), &[], &current, &worker::cancelled());
    assert!(matches!(result, Err(Cancelled)));
}

// RG-240, RG-636 : un fichier choisi seul, accepté, refusé puis absent.
#[test]
fn a_single_file_is_accepted_or_refused() {
    let test = TestFolder::new();
    write(test.path(), &["pom.xml", "package.json"]);
    let look = |name: &str| {
        let chosen = test.path().join(name);
        look_at(&chosen, &[], &CurrentFolder::default(), &Cancel::default()).expect("not cancelled")
    };
    let Answer::Files(found) = look("pom.xml") else {
        panic!("a file expected");
    };
    assert_eq!(found.files, [(test.path().join("pom.xml"), FileKind::Pom)]);
    assert_eq!(look("package.json"), Answer::NotAccepted);
    assert_eq!(look("absent.jar"), Answer::Unreachable);
}
