use super::*;
use crate::{core::worker, system::folder::folder_test::TestFolder};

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
