use super::*;

// RG-642 : l'exemple de la PEP 440, complété.
#[test]
fn versions_are_sorted_like_pip() {
    let sorted = [
        "1.0.dev456",
        "1.0a1",
        "1.0a2.dev456",
        "1.0a12.dev456",
        "1.0a12",
        "1.0b1.dev456",
        "1.0b2",
        "1.0b2.post345.dev456",
        "1.0b2.post345",
        "1.0rc1.dev456",
        "1.0rc1",
        "1.0",
        "1.0+abc.5",
        "1.0+abc.7",
        "1.0+5",
        "1.0.post456.dev34",
        "1.0.post456",
        "1.0.15",
        "1.1.dev1",
        "1.10",
        "20201212113344556677889900",
        "1!0.1",
    ];
    for (index, a) in sorted.iter().enumerate() {
        assert!(is_valid(a), "{a}");
        for (other, b) in sorted.iter().enumerate() {
            assert_eq!(compare(a, b), index.cmp(&other), "{a} {b}");
        }
    }
}

// Plusieurs écritures de la même version.
#[test]
fn several_writings_are_the_same_version() {
    for (a, b) in [
        ("2.2", "2.2.0"),
        ("v1.0", "1.0"),
        ("1.0-alpha.1", "1.0a1"),
        ("1.0_RC1", "1.0rc1"),
        ("1.0-1", "1.0.post1"),
        ("1.0.rev2", "1.0.post2"),
        ("01.0", "1.0"),
    ] {
        assert_eq!(compare(a, b), Ordering::Equal, "{a} {b}");
        assert!(is_valid(a), "{a}");
    }
}

#[test]
fn an_invalid_version_is_noticed() {
    for version in ["", "1.24.*", "=5.1", "main", "1.0truc", "1.0é", "x!1.0"] {
        assert!(!is_valid(version), "{version}");
    }
}
