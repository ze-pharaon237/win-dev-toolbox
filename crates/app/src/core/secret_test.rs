use super::*;

// RG-769 : ce que fait le champ.
#[test]
fn letters_are_added_and_removed_at_the_end() {
    let mut secret = Secret::default();
    secret.push("aé");
    secret.push("😀\r\n");
    assert_eq!((secret.bytes(), secret.count()), ("aé😀".as_bytes(), 3));
    secret.pop();
    secret.pop();
    assert_eq!((secret.bytes(), secret.count()), (&b"a"[..], 1));
    secret.pop();
    secret.pop();
    assert!(secret.is_empty());
}

// RG-769 : la mémoire n'est jamais déplacée, et rien ne reste après un effacement.
#[test]
fn the_memory_never_moves() {
    let mut secret = Secret::default();
    let place = secret.0.as_ptr();
    for _ in 0..ROOM + 10 {
        secret.push("x");
    }
    assert_eq!((secret.0.len(), secret.0.as_ptr()), (ROOM, place));
    secret.clear();
    secret.push("yy");
    assert_eq!((secret.0.as_ptr(), secret.0.capacity()), (place, ROOM));
    // Trop long en une fois : rien n'est coupé.
    secret.push(&"z".repeat(ROOM));
    assert_eq!(secret.bytes(), b"yy");
}
