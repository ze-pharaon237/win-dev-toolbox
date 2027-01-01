use super::*;
use crate::test_bench::assert_readable;

// RG-504, RG-40
#[test]
fn a_token_is_readable_in_every_native_theme() {
    assert_readable(&[HEADER, CONTENT, SIGNATURE], &MAIN);
}
