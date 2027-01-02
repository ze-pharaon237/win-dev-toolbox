use super::*;
use crate::test_bench::TestFolder;

fn passwords() -> Passwords {
    Passwords {
        single: "faux-un".to_owned(),
        single_label: String::new(),
        by_label: vec![("dev".to_owned(), "faux-deux".to_owned())],
    }
}

// RG-236, RG-237, RG-239 : chiffrés, puis en clair, puis chiffrés de nouveau.
#[test]
fn the_passwords_follow_the_setting() {
    let folder = TestFolder::new();
    let kept = KeptPage::new(Some(folder.path()));
    let path = folder.path().join("session/ansible-vault/passwords.json");
    let is_clear = || {
        let text = fs::read_to_string(&path).expect("kept passwords");
        assert_eq!(text.contains("faux-un"), text.contains("faux-deux"));
        text.contains("faux-un")
    };
    kept.write_passwords(passwords(), true).expect("written");
    assert!(!is_clear());
    for is_encrypted in [false, true] {
        assert_eq!(kept.read_passwords(), Some(passwords()));
        kept.convert_passwords(is_encrypted).expect("written");
        assert_eq!(is_clear(), !is_encrypted);
    }
    // Un fichier d'un autre compte : rien n'est lu, et le réglage le supprime.
    fs::write(&path, r#"{"encrypted":"YXV0cmU="}"#).expect("fake file");
    assert_eq!(kept.read_passwords(), None);
    kept.convert_passwords(false).expect("removed");
    assert!(!path.exists());
    kept.write_passwords(passwords(), true).expect("written");
    assert!(kept.remove() && !path.exists());
}
