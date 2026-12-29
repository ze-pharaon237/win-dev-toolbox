use super::*;

// RG-237 : sous Windows, ce test passerait par le vrai chiffrement.
#[test]
fn a_secret_comes_back() {
    for secret in [&b""[..], b"faux-secret", &[0, 255, 10]] {
        let protected = protect(secret).expect("protected");
        assert_ne!(protected, secret);
        assert_eq!(unprotect(&protected).as_deref(), Some(secret));
    }
    assert_eq!(unprotect(b"faux-secret"), None);
}
