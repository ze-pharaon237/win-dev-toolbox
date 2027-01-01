use super::*;
use crate::test_bench::assert_readable;

// RG-551, RG-40 : le nom d'une gravité sur les fonds de l'appli. RG-553 : ce que la recherche surligne, dont
// l'identifiant, qui a l'aspect d'un lien. Un point et un trait ont toujours un nom à côté ou au survol.
#[test]
fn severities_are_readable_in_every_native_theme() {
    assert_readable(&[CRITICAL, HIGH, MEDIUM, LOW], &MAIN);
    assert_readable(&[themes::TEXT, themes::INFO], &[FOUND]);
    assert_readable(&[FIXED_VERSION], &[FIXED_FILL]);
}
