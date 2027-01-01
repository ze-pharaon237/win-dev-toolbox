use super::*;

// RG-195 : les espaces autour sont retirés et signalés, pas ceux du milieu.
#[test]
fn outer_spaces_are_removed_like_ansible_does() {
    assert_eq!(clean(" \tfaux mot\r\n"), "faux mot");
    assert!(has_outer_space("faux "));
    assert!(!has_outer_space("faux mot"));
    assert_eq!(clean(" \n "), "");
    // Python garde l'espace insécable.
    assert_eq!(clean("\u{a0}faux\u{a0}"), "\u{a0}faux\u{a0}");
}
