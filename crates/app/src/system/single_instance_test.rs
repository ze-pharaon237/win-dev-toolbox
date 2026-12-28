use std::fs;

use super::*;
use crate::system::folder::folder_test::TestFolder;

// RG-05 : deux dossiers ont deux verrous, un même dossier écrit autrement n'en a qu'un.
#[test]
fn each_folder_has_its_own_name() {
    let test = TestFolder::new();
    let (prod, dev) = (test.path().join("prod"), test.path().join("dev"));
    for folder in [&prod, &dev] {
        fs::create_dir(folder).expect("test folder created");
    }
    assert_ne!(name_for(&prod), name_for(&dev));
    assert_eq!(name_for(&prod), name_for(&dev.join("..").join("prod")));
    // Ces dossiers n'existent pas : seule la casse est comparée.
    let (upper, lower) = (Path::new("/none/Prod"), Path::new("/none/prod"));
    assert_eq!(name_for(upper), name_for(lower));
}

// Windows refuse « \ » dans un nom, et coupe à 260 caractères.
#[test]
fn the_name_is_accepted_by_windows() {
    let name = name_for(Path::new(&"C:\\long folder".repeat(100)));
    assert!(name.len() < 100 && !name.contains('\\'), "{name}");
}
