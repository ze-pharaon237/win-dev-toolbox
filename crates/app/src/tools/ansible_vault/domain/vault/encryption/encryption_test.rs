use super::*;
use crate::core::worker::cancelled;

const SALT: [u8; SALT_SIZE] = [7; SALT_SIZE];

/// `padded` est déjà complété : un test peut ainsi se tromper exprès.
fn seal_padded(padded: Vec<u8>, password: &str) -> String {
    encrypt_padded(padded, password, &SALT, &Cancel::default()).expect("not cancelled")
}

/// Un vault entier, pour les cas que les vaults d'Ansible ne couvrent pas.
pub fn seal(content: &[u8], password: &str) -> String {
    let digits = encrypt(content, password, &SALT, &Cancel::default()).expect("not cancelled");
    format!("$ANSIBLE_VAULT;1.1;AES256\n{digits}\n")
}

fn open(digits: &str, password: &str) -> Option<Opened> {
    let opened = Sealed::parse(digits)?.open(password, &Cancel::default());
    Some(opened.expect("not cancelled"))
}

// RG-177 : une fin incorrecte n'affiche rien, même si l'empreinte est bonne.
#[test]
fn a_wrong_padding_is_never_shown() {
    let mut good = vec![b'a'; 12];
    good.extend([4; 4]);
    assert_eq!(
        open(&seal_padded(good, "faux"), "faux"),
        Some(Opened::Content(vec![b'a'; 12]))
    );
    for end in [[0; 4], [17; 4], [3, 4, 4, 4]] {
        let mut bad = vec![b'a'; 12];
        bad.extend(end);
        let opened = open(&seal_padded(bad, "faux"), "faux");
        assert_eq!(opened, Some(Opened::Damaged), "{end:?}");
    }
}

#[test]
fn an_incomplete_vault_is_not_read() {
    let digits = seal_padded(vec![1; 16], "faux");
    assert!(Sealed::parse(&digits).is_some());
    for size in [0, 1, 2, 60, 130, digits.len() - 1, digits.len() - 2] {
        assert!(Sealed::parse(&digits[..size]).is_none(), "{size}");
    }
    // Une ligne de trop à l'intérieur.
    assert!(Sealed::parse(&(digits + "0a")).is_none());
}

// RG-145
#[test]
fn a_cancelled_opening_stops() {
    let digits = seal_padded(vec![1; 16], "faux");
    let sealed = Sealed::parse(&digits).expect("a complete vault");
    assert_eq!(sealed.open("faux", &cancelled()), Err(Cancelled));
}

// F-39, RG-183 : avec le sel d'un vault d'Ansible, exactement les mêmes chiffres. Ce que l'outil chiffre
// est donc lisible par Ansible.
#[test]
fn the_same_salt_gives_what_ansible_wrote() {
    for (vault, content, password) in [
        (
            include_str!("../../../test_vaults/file-1.1.txt"),
            "utilisateur: test\nmot: valeur-fausse\n",
            "faux-mot-de-passe",
        ),
        (
            include_str!("../../../test_vaults/file-1.2.txt"),
            "valeur-fausse",
            "faux-mot-de-passe",
        ),
        (
            include_str!("../../../test_vaults/accents.txt"),
            "été, œuf, 日本\n",
            "faux mot de passe é",
        ),
        (
            include_str!("../../../test_vaults/empty.txt"),
            "",
            "faux-mot-de-passe",
        ),
        (
            include_str!("../../../test_vaults/crlf.txt"),
            "un\r\ndeux\r\n",
            "faux-mot-de-passe",
        ),
    ] {
        let digits: String = vault.lines().skip(1).collect();
        let salt = Sealed::parse(&digits).expect("a complete vault").salt;
        let made = encrypt(content.as_bytes(), password, &salt, &Cancel::default());
        assert_eq!(made, Ok(digits));
    }
}

// RG-183
#[test]
fn each_salt_is_different() {
    assert_ne!(new_salt(), new_salt());
}

// RG-187 : autour de la taille d'un bloc, où la fin ajoutée change de longueur.
#[test]
fn any_size_comes_back() {
    for size in [0, 1, 15, 16, 17, 32, CHUNK - 1, CHUNK, CHUNK + 1] {
        let content = vec![b'a'; size];
        let made = encrypt(&content, "faux", &SALT, &Cancel::default()).expect("not cancelled");
        assert_eq!(
            open(&made, "faux"),
            Some(Opened::Content(content)),
            "{size}"
        );
    }
}

// RG-145
#[test]
fn a_cancelled_encryption_stops() {
    assert_eq!(
        encrypt(b"faux", "faux", &SALT, &cancelled()),
        Err(Cancelled)
    );
}
