use super::*;
use crate::{core::kept_files::KeptFiles as _, test_bench::TestFolder};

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

// RG-767, RG-770, RG-776 : en clair dans une sauvegarde protégée, et chiffrés de nouveau à la restauration.
#[test]
fn the_passwords_can_move_to_another_pc() {
    let folder = TestFolder::new();
    let kept = KeptPage::new(Some(folder.path()));
    let name = "session/ansible-vault/passwords.json";
    let path = folder.path().join(name);
    kept.write_passwords(passwords(), true).expect("written");
    for keeps_encryption in [true, false] {
        assert!(PortablePage.sealing(name, &path).is_some());
        let taken = PortablePage.take_out(name, &path, keeps_encryption);
        let taken = taken.expect("readable").expect("encrypted");
        assert!(taken.is_sealed);
        assert!(String::from_utf8_lossy(&taken.content).contains("faux-un"));
        let sealed = PortablePage
            .put_back(name, taken.content)
            .expect("encrypted");
        assert!(!String::from_utf8_lossy(&sealed).contains("faux-un"));
        fs::write(&path, sealed).expect("written");
        assert_eq!(kept.read_passwords(), Some(passwords()));
    }
    // Gardés en clair (RG-237), ou illisibles ici : copiés tels quels.
    fs::write(&path, r#"{"encrypted":"YXV0cmU="}"#).expect("fake file");
    assert!(PortablePage.sealing(name, &path).is_none());
    kept.write_passwords(passwords(), false).expect("written");
    assert!(PortablePage.sealing(name, &path).is_none());
    let taken = PortablePage.take_out(name, &path, true);
    assert!(taken.expect("readable").is_none());
}
