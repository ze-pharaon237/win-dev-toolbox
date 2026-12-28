use super::*;

// RG-125, RG-150 : la taille décide, jusqu'à mon choix.
#[test]
fn the_lock_follows_the_size_until_i_choose() {
    let mut field = TextField::default();
    assert!(!field.is_locked());
    field.set("a".repeat(EDIT_LIMIT + 1));
    assert!(field.is_locked());
    field.toggle_lock();
    assert!(!field.is_locked());
    field.set("a".to_owned());
    field.toggle_lock();
    assert!(field.is_locked());
    field.set_lock(None);
    assert!(!field.is_locked());
}
