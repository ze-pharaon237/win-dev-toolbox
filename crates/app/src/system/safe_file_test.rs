use super::*;
use crate::system::folder::folder_test::TestFolder;

// RG-124 : les dossiers sont créés, le fichier est remplacé en entier et rien d'autre ne reste.
#[test]
fn a_file_is_created_then_replaced() {
    let test = TestFolder::new();
    let temporary = test.path().join("work/file");
    let target = test.path().join("kept/file.json");
    for content in ["a long first version", "second"] {
        replace(&temporary, &target, content.as_bytes()).expect("file replaced");
        assert_eq!(fs::read_to_string(&target).expect("a file"), content);
        assert!(!temporary.exists());
    }
}

// RG-124 : une écriture impossible laisse la version précédente intacte, sans reste.
#[test]
fn a_failure_keeps_the_previous_version() {
    let test = TestFolder::new();
    let temporary = test.path().join("work");
    let target = test.path().join("kept");
    // Un dossier non vide ne peut pas être remplacé par un fichier.
    fs::create_dir_all(target.join("inside")).expect("fake folder");
    assert!(replace(&temporary, &target, b"new").is_err());
    assert!(target.join("inside").exists());
    assert!(!temporary.exists());
}
