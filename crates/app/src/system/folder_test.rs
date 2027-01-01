use super::*;
use crate::test_bench::TestFolder;

// RG-13, RG-41 : l'essai d'écriture ne laisse rien derrière lui.
#[test]
fn a_normal_folder_is_writable_and_stays_empty() {
    let test = TestFolder::new();
    assert_eq!(test.app_folder().writable_root(), Some(test.path()));
    assert!(test.names().is_empty());
}

// RG-41 : un dossier non modifiable est reconnu, et reste lisible.
#[test]
fn a_read_only_folder_is_detected() {
    let test = TestFolder::new();
    test.set_read_only(true);
    let folder = test.app_folder();
    assert_eq!(folder.root(), Some(test.path()));
    assert_eq!(folder.writable_root(), None);
}

#[test]
fn an_unknown_folder_is_not_writable() {
    assert_eq!(AppFolder::new(None).writable_root(), None);
}

// RG-295 : un dossier WSL ou partagé est reconnu, un disque de Windows ne l'est pas.
#[test]
fn a_network_folder_is_recognized() {
    for (path, expected) in [
        (r"\\wsl.localhost\Ubuntu\home\moi\dist", true),
        (r"\\wsl$\Ubuntu\home\moi\dist", true),
        (r"\\serveur\partage\appli", true),
        (r"\\?\UNC\serveur\partage\appli", true),
        (r"C:\Outils\appli", false),
        (r"\\?\C:\Outils\appli", false),
        (r"Z:\appli", false),
        ("", false),
    ] {
        assert_eq!(is_on_network(Path::new(path)), expected, "{path}");
    }
}
