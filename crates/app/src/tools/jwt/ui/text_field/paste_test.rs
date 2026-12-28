use super::*;

#[test]
fn a_letter_position_becomes_a_byte_position() {
    assert_eq!(byte_of("aéb", 2), 3);
    assert_eq!(byte_of("aéb", 9), 4);
}
