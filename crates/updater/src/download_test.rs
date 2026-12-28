use super::*;
use crate::{
    github::newer_release,
    test_tools::{FILES_URL, FakeGitHub, Page, SETUP_CONTENT, SETUP_URL, TestFolder},
};

fn release() -> Release {
    let current = "0.6.0".parse().expect("valid version");
    newer_release(&FakeGitHub::publishing_0_7_0(), current)
        .expect("valid answer")
        .expect("newer version")
}

fn names(folder: &Path) -> Vec<String> {
    fs::read_dir(folder)
        .expect("readable folder")
        .map(|entry| entry.expect("readable entry").file_name())
        .map(|name| name.to_string_lossy().into_owned())
        .collect()
}

// RG-51 : le bon fichier est gardé, et rien ne reste de l'essai précédent.
#[test]
fn a_checked_file_is_ready_to_install() {
    let test = TestFolder::new();
    test.write("update/old", "fake");
    let folder = test.path().join("update");
    let network = FakeGitHub::publishing_0_7_0();
    assert_eq!(download(&network, &release(), &folder), Ok(()));
    assert_eq!(*network.asked.borrow(), [SETUP_URL, FILES_URL]);
    assert_eq!(names(&folder), [SETUP]);
    let setup = folder.join(SETUP);
    assert_eq!(fs::read(&setup).expect("setup"), SETUP_CONTENT);
    assert_eq!(digest_of(&setup).ok(), Some(release().digest));
}

// RG-51, RG-54 : fichier modifié, absent, servi par une autre adresse, ou réseau coupé. Rien n'est gardé.
#[test]
fn a_bad_download_is_deleted() {
    let changed = Page::Content(b"fake setuq".to_vec());
    let elsewhere = Page::Redirect("https://example.org/setup.exe");
    for (page, expected) in [
        (Some(changed), Failure::Invalid),
        (Some(elsewhere), Failure::Invalid),
        (Some(Page::Status(404)), Failure::Invalid),
        (Some(Page::Status(503)), Failure::Refused),
        (None, Failure::Network),
    ] {
        let test = TestFolder::new();
        let network = match page {
            Some(page) => FakeGitHub::default().with(SETUP_URL, page),
            None => FakeGitHub::default(),
        };
        let result = download(&network, &release(), test.path());
        assert_eq!(result, Err(expected));
        assert!(names(test.path()).is_empty(), "{expected:?}");
    }
}

#[test]
fn a_full_or_blocked_disk_is_reported() {
    let test = TestFolder::new();
    test.write(".cache", "a file where the folder should be");
    let folder = test.path().join(".cache/update");
    let network = FakeGitHub::publishing_0_7_0();
    assert_eq!(download(&network, &release(), &folder), Err(Failure::Disk));
    assert!(network.asked.borrow().is_empty());
}
