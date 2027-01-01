use super::*;

// RG-100, RG-129, RG-234 : les bornes, et une valeur démesurée écrite à la main.
#[test]
fn limits_and_delays_are_converted() {
    assert_eq!(text_limit(25), 25 * 1024);
    assert_eq!(text_limit(0), usize::MAX);
    assert_eq!(delay(0), Duration::ZERO);
    assert_eq!(delay(u32::MAX), Duration::from_secs(10));
    assert!(SIZES.contains(&DEFAULT_SIZE));
    assert!(DELAYS.contains(&DEFAULT_DELAY));
}
