use super::*;

// RG-642
#[test]
fn versions_are_sorted_like_rubygems() {
    let sorted = [
        "1.0.a",
        "1.0.beta.2",
        "1.0.beta.11",
        "1.0-alpha",
        "1.0-rc1",
        "1.0",
        "1.0.1.beta",
        "1.0.1",
        "1.0.9",
        "1.0.10",
        "2.0",
        "20201212113344556677889900",
    ];
    for (index, a) in sorted.iter().enumerate() {
        for (other, b) in sorted.iter().enumerate() {
            assert_eq!(compare(a, b), index.cmp(&other), "{a} {b}");
        }
    }
    for (a, b) in [
        ("1.0", "1.0.0"),
        ("1", "1.0"),
        ("1.0.beta", "1.beta"),
        ("1.01", "1.1"),
    ] {
        assert_eq!(compare(a, b), Ordering::Equal, "{a} {b}");
    }
}
