use std::{fs, path::Path};

use update_protocol::Failure;

use super::*;
use crate::test_tools::{FILES_URL, FakeGitHub, LATEST, SETUP_URL, TestFolder};

fn version(text: &str) -> Version {
    text.parse().expect("valid version")
}

// RG-50 : chercher ne télécharge et n'écrit rien. Seul « download » le fait.
#[test]
fn checking_only_announces_the_version() {
    let network = FakeGitHub::publishing_0_7_0();
    let reply = search(&network, version("0.6.0"), None);
    assert_eq!(reply, Reply::Available(version("0.7.0")));
    assert_eq!(*network.asked.borrow(), [LATEST]);

    let test = TestFolder::new();
    let folder = update_folder(test.path());
    let network = FakeGitHub::publishing_0_7_0();
    let reply = search(&network, version("0.6.0"), Some(&folder));
    assert!(matches!(reply, Reply::Ready(new, _) if new == version("0.7.0")));
    assert_eq!(*network.asked.borrow(), [LATEST, SETUP_URL, FILES_URL]);
    assert!(folder.join(download::SETUP).is_file());
}

#[test]
fn the_same_version_is_up_to_date() {
    let test = TestFolder::new();
    let network = FakeGitHub::publishing_0_7_0();
    let folder = update_folder(test.path());
    let reply = search(&network, version("0.7.0"), Some(&folder));
    assert_eq!(reply, Reply::UpToDate);
    assert!(!folder.exists());
}

// RG-54 : sans réseau, une réponse le dit.
#[test]
fn a_network_failure_is_reported() {
    let reply = search(&FakeGitHub::default(), version("0.6.0"), None);
    assert_eq!(reply, Reply::Failed(Failure::Network));
}

// RG-45 : un seul fichier se connecte.
#[test]
fn only_one_file_uses_the_network() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for entry in fs::read_dir(source).expect("readable source folder") {
        let path = entry.expect("readable entry").path();
        let code = fs::read_to_string(&path).expect("readable source file");
        let name = path.file_name().expect("file name").to_string_lossy();
        let connects = code.contains(concat!("Win32", "::", "Networking"))
            || code.contains(concat!("std", "::", "net"));
        assert_eq!(connects, name == "winhttp.rs", "{name}");
    }
}
