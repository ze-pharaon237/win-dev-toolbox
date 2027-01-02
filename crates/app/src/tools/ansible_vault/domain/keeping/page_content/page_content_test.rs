use super::*;
use crate::tools::ansible_vault::domain::{
    linked::{Passwords, Report, Request, State, run},
    yaml::value_list::value_list_test::file,
};

const PASSWORD: &str = "faux-mot-de-passe";
const NAMED: &str = include_str!("../../../test_vaults/string-named.txt");
const BINARY: &str = include_str!("../../../test_vaults/binary.txt");

fn compute(request: Request) -> Report {
    run(request, &Cancel::default()).expect("not cancelled")
}

fn read(encrypted: &str) -> Report {
    compute(Request::Read {
        encrypted: encrypted.to_owned(),
        passwords: Passwords {
            single: PASSWORD.to_owned(),
            single_label: String::new(),
            by_label: Vec::new(),
        },
        progress: Arc::default(),
    })
}

fn follow(list: List, password: &str) -> Report {
    compute(Request::FollowList {
        list,
        passwords: vec![password.to_owned()],
        progress: Arc::default(),
    })
}

/// RG-196 : aucun mot de passe dans ce qui sera écrit.
fn store_and_load(content: &PageContent) -> PageContent {
    let (bytes, passwords) = content.to_bytes().expect("valid JSON");
    let text = String::from_utf8(bytes).expect("UTF-8");
    for password in passwords.iter().filter(|password| !password.is_empty()) {
        assert!(!text.contains(password.as_str()));
    }
    assert!(PageContent::from_bytes(b"{}", &passwords).is_none());
    // Un mot de passe qui manque ne donne jamais un contenu faux.
    assert!(PageContent::from_bytes(text.as_bytes(), &[]).is_none());
    PageContent::from_bytes(text.as_bytes(), &passwords).expect("the same content")
}

// RG-210 : un vault seul revient avec ce qu'on en sait, sans être déchiffré de nouveau.
#[test]
fn a_single_vault_comes_back() {
    for vault in [NAMED, BINARY] {
        let report = read(vault);
        let content = PageContent {
            encrypted: vault.to_owned(),
            clear: "faux".to_owned(),
            label: "dev".to_owned(),
            name: "nom".to_owned(),
            saved: report.known.opened.clone(),
            known: report.known,
            list: None,
        };
        let back = store_and_load(&content);
        assert_eq!(
            (&*back.encrypted, &*back.clear, &*back.label, &*back.name),
            (vault, "faux", "dev", "nom")
        );
        let original = back.known.original.expect("the pasted vault");
        assert_eq!(original.text, vault);
        assert!(back.known.opened == content.known.opened && back.saved == content.saved);
        // Un même secret reste partagé.
        let secrets = [back.known.opened, back.saved].map(|secret| secret.expect("a secret"));
        assert!(Arc::ptr_eq(&secrets[0], &secrets[1]));
    }
}

// RG-210, RG-199, RG-184 : une liste modifiée revient, et ses originaux aussi.
#[test]
fn a_list_comes_back() {
    let text = file();
    let mut list = read(&text).list.expect("a list");
    list.set_text(0, "autre");
    let report = follow(list, "nouveau");
    assert_eq!(report.state, State::NewPassword);
    let content = PageContent {
        encrypted: report.encrypted.expect("the new file"),
        list: report.list,
        ..PageContent::default()
    };
    let list = store_and_load(&content).list.expect("a list");
    assert!(list.write() == content.encrypted);
    assert_eq!(list.text(0), Some("autre"));
    assert!(list.has_uncopied_change(&["nouveau".to_owned()]));
    let mut list = list;
    list.set_text(0, "valeur-fausse");
    let report = follow(list, PASSWORD);
    assert_eq!(report.state, State::Opened);
    assert!(report.encrypted.as_deref() == Some(&*text));
}
