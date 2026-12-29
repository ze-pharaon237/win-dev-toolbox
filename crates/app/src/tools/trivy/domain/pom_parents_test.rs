use super::*;
use crate::system::folder::folder_test::TestFolder;

fn pom(parent: &str) -> String {
    format!("<?xml version=\"1.0\"?>\n<project>{parent}<artifactId>demo</artifactId></project>")
}

fn write(test: &TestFolder, name: &str, content: &str) -> PathBuf {
    let path = test.path().join(name);
    fs::create_dir_all(path.parent().expect("a folder")).expect("folder created");
    fs::write(&path, content).expect("file written");
    path
}

// RG-282
#[test]
fn the_parent_path_is_read() {
    let path = |text: &str| parent_path(&pom(text));
    let default = Some(DEFAULT_PARENT.to_owned());
    assert_eq!(path(""), None);
    assert_eq!(path("<parent><version>1</version></parent>"), default);
    assert_eq!(path("<parent><relativePath/></parent>"), default);
    let written = "<parent><relativePath> ../base </relativePath></parent>";
    assert_eq!(path(written).as_deref(), Some("../base"));
    // Un commentaire, et un « parent » qui n'est pas celui du projet.
    assert_eq!(path("<!-- <parent></parent> -->"), None);
    assert_eq!(path("<build><parent>x</parent></build>"), None);
    assert_eq!(parent_path("<project><parent"), None);
    assert_eq!(parent_path("ceci n'est pas du XML > <"), None);
}

// RG-282 : deux niveaux, le premier par le chemin habituel, le second par un dossier.
#[test]
fn two_levels_of_parents_are_found() {
    let test = TestFolder::new();
    let child = write(&test, "a/b/pom.xml", &pom("<parent></parent>"));
    let link = "<parent><relativePath>../base</relativePath></parent>";
    let parent = write(&test, "a/pom.xml", &pom(link));
    let top = write(&test, "base/pom.xml", &pom(""));
    assert_eq!(with_parents(&child).expect("read"), [child, parent, top]);
}

// RG-282 : un parent absent n'empêche rien.
#[test]
fn a_missing_parent_is_ignored() {
    let test = TestFolder::new();
    let child = write(&test, "a/pom.xml", &pom("<parent></parent>"));
    assert_eq!(with_parents(&child).expect("read"), [child]);
    assert!(with_parents(&test.path().join("pom.xml")).is_err());
}

#[test]
fn a_loop_of_parents_ends() {
    let test = TestFolder::new();
    let link = |name| {
        pom(&format!(
            "<parent><relativePath>{name}</relativePath></parent>"
        ))
    };
    let first = write(&test, "a/pom.xml", &link("../b"));
    let second = write(&test, "b/pom.xml", &link("../a/pom.xml"));
    assert_eq!(with_parents(&first).expect("read"), [first, second]);
}
