use super::*;

// RG-247 : vide, valide et interdit.
#[test]
fn a_tag_has_a_few_allowed_characters() {
    assert_eq!(parse(""), Some("latest"));
    assert_eq!(parse("  "), Some("latest"));
    assert_eq!(parse(" 1.10_rc-2 "), Some("1.10_rc-2"));
    for wrong in ["été", "1/2", "a b", "a:b", "a\\b"] {
        assert_eq!(parse(wrong), None, "{wrong}");
    }
}

// RG-262
#[test]
fn tags_are_sorted_from_newest_to_oldest() {
    let mut tags = [
        "1.9", "dev", "1.0-rc1", "1.10", "latest", "1.0", "1.0.1", "2.0",
    ];
    tags.sort_by(|a, b| newest_first(a, b));
    let expected = [
        "latest", "dev", "2.0", "1.10", "1.9", "1.0.1", "1.0", "1.0-rc1",
    ];
    assert_eq!(tags, expected);
    // Plus long que le plus grand nombre de Rust.
    let huge = "9".repeat(50);
    assert_eq!(newest_first(&huge, "10"), Ordering::Less);
}
