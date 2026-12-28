use super::*;

// RG-138 : aucun bloc ne disparaît, même avec une taille extrême ou une place trop petite.
#[test]
fn both_sides_keep_their_minimum() {
    for share in [-1.0, 0.0, 0.5, 1.0, 9.0] {
        for room in [560.0, 850.0, 2000.0] {
            let first = first_size(room, share, MIN_WIDTH);
            assert!((MIN_WIDTH..=room - MIN_WIDTH).contains(&first), "{room}");
        }
        assert_eq!(first_size(100.0, share, MIN_WIDTH), 50.0);
        assert_eq!(first_size(0.0, share, MIN_WIDTH), 0.0);
    }
    assert_eq!(first_size(1000.0, 0.45, MIN_WIDTH), 450.0);
}
