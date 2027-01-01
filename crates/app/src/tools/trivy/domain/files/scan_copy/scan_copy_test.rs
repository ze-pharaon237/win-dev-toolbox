use super::*;
use crate::{core::worker, test_bench::TestFolder};

fn write(path: &Path, content: &[u8]) {
    fs::create_dir_all(path.parent().expect("a folder")).expect("folder created");
    fs::write(path, content).expect("file written");
}

fn copy(sources: &Sources, folder: &Path) -> PathBuf {
    let copy = sources.copy(folder, &Cancel::default());
    folder.join(copy.expect("not cancelled").expect("copied"))
}

// RG-240 : copie identique, original inchangé. Plus d'un morceau, et un nom avec des accents.
#[test]
fn the_copy_is_identical_and_the_original_stays() {
    let test = TestFolder::new();
    let original = test.path().join("projet été/démo.jar");
    let content: Vec<u8> = (0..CHUNK + 10).map(|index| index as u8).collect();
    write(&original, &content);
    let sources = Sources::find(&original, FileKind::Jar).expect("found");
    assert_eq!(sources.bytes, content.len() as u64);
    let copied = copy(&sources, &test.path().join("copie"));
    assert_eq!(copied, test.path().join("copie/démo.jar"));
    assert!(fs::read(&copied).expect("copied") == content);
    assert!(fs::read(&original).expect("still there") == content);
}

// RG-282 : deux niveaux de parents, à la même place les uns par rapport aux autres.
#[test]
fn a_pom_is_copied_with_its_parents() {
    let test = TestFolder::new();
    let parent = b"<project><parent></parent></project>";
    write(&test.path().join("racine/pom.xml"), b"<project></project>");
    write(&test.path().join("racine/milieu/pom.xml"), parent);
    let child = test.path().join("racine/milieu/module/pom.xml");
    write(&child, parent);
    let sources = Sources::find(&child, FileKind::Pom).expect("found");
    let folder = test.path().join("copie");
    assert_eq!(
        copy(&sources, &folder),
        folder.join("milieu/module/pom.xml")
    );
    assert!(folder.join("milieu/pom.xml").is_file());
    assert!(folder.join("pom.xml").is_file());
}

#[test]
fn a_missing_file_or_a_folder_is_refused() {
    let test = TestFolder::new();
    assert!(Sources::find(&test.path().join("api.jar"), FileKind::Jar).is_err());
    fs::create_dir(test.path().join("dossier.jar")).expect("folder created");
    assert!(Sources::find(&test.path().join("dossier.jar"), FileKind::Jar).is_err());
}

// Disque plein ou dossier refusé : l'erreur est rendue, sans plantage.
#[test]
fn an_impossible_copy_is_reported() {
    let test = TestFolder::new();
    let original = test.path().join("api.jar");
    write(&original, b"faux");
    let sources = Sources::find(&original, FileKind::Jar).expect("found");
    // Un fichier occupe la place du dossier.
    let result = sources.copy(&original, &Cancel::default());
    assert!(matches!(result, Ok(Err(CopyError::NotWritten(_)))));
    fs::remove_file(&original).expect("removed");
    let result = sources.copy(&test.path().join("copie"), &Cancel::default());
    assert!(matches!(result, Ok(Err(CopyError::Unreadable))));
}

// RG-256
#[test]
fn a_copy_can_be_cancelled() {
    let test = TestFolder::new();
    let original = test.path().join("api.jar");
    write(&original, b"faux");
    let sources = Sources::find(&original, FileKind::Jar).expect("found");
    let result = sources.copy(&test.path().join("copie"), &worker::cancelled());
    assert!(matches!(result, Err(Cancelled)));
}

// RG-636 : Trivy veut le nom exact, majuscules comprises. Un `.jar` garde le sien.
#[test]
fn a_copy_has_the_name_trivy_expects() {
    let test = TestFolder::new();
    for (name, kind, expected) in [
        ("cargo.lock", FileKind::CargoLock, "Cargo.lock"),
        ("API.JAR", FileKind::Jar, "API.JAR"),
    ] {
        let original = test.path().join(name);
        write(&original, b"faux");
        let sources = Sources::find(&original, kind).expect("found");
        let folder = test.path().join("copie");
        assert_eq!(copy(&sources, &folder), folder.join(expected));
        assert!(original.is_file());
    }
}

// RG-637, RG-649 : le fichier voisin n'est pas copié. Pour Julia, l'appli écrit le sien.
#[test]
fn only_the_chosen_file_is_copied() {
    let test = TestFolder::new();
    let project = test.path().join("projet");
    write(&project.join("package.json"), b"{}");
    write(&project.join("yarn.lock"), b"");
    write(&project.join("Project.toml"), b"name = \"prive\"");
    write(
        &project.join("Manifest.toml"),
        b"[[HTTP]]\nuuid = \"cd3eb016\"",
    );
    let files = |folder: &Path| {
        let entries = fs::read_dir(folder).expect("readable");
        let mut names: Vec<_> = entries
            .map(|entry| entry.expect("readable").file_name())
            .collect();
        names.sort();
        names
    };
    let folder = test.path().join("yarn");
    let yarn = Sources::find(&project.join("yarn.lock"), FileKind::YarnLock);
    copy(&yarn.expect("found"), &folder);
    assert_eq!(files(&folder), ["yarn.lock"]);
    let folder = test.path().join("julia");
    let julia = Sources::find(&project.join("Manifest.toml"), FileKind::JuliaManifest);
    copy(&julia.expect("found"), &folder);
    assert_eq!(files(&folder), ["Manifest.toml", "Project.toml"]);
    let written = fs::read_to_string(folder.join("Project.toml")).expect("readable");
    assert!(written.contains("cd3eb016") && !written.contains("prive"));
}
