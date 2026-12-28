use super::*;
use crate::core::worker::cancelled;

fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Un contenu chiffré comme le fait Ansible, avec un sel fixe. `padded` est déjà complété : un test
/// peut ainsi se tromper exprès.
fn seal_padded(mut padded: Vec<u8>, password: &str) -> String {
    let salt = [7; 32];
    let keys = Keys::new(password, &salt);
    Ctr128BE::<Aes256>::new(&keys.encryption.into(), &keys.start.into())
        .apply_keystream(&mut padded);
    let mut digest = Hmac::<Sha256>::new_from_slice(&keys.digest).expect("any key size");
    digest.update(&padded);
    let digest = digest.finalize().into_bytes();
    let parts = [to_hex(&salt), to_hex(&digest), to_hex(&padded)];
    to_hex(parts.join("\n").as_bytes())
}

/// Un vault entier, pour les cas que les vaults d'Ansible ne couvrent pas.
pub fn seal(content: &[u8], password: &str) -> String {
    let count = BLOCK_SIZE - content.len() % BLOCK_SIZE;
    let mut padded = content.to_vec();
    padded.resize(content.len() + count, count as u8);
    format!(
        "$ANSIBLE_VAULT;1.1;AES256\n{}\n",
        seal_padded(padded, password)
    )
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
