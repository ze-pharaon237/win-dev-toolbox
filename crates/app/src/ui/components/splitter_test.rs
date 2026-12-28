use super::*;

// RG-138 : aucun bloc ne disparaît, même avec une taille extrême ou une place trop petite.
#[test]
fn both_sides_keep_their_minimum() {
    for share in [-1.0, 0.0, 0.5, 1.0, 9.0] {
        for room in [560.0, 850.0, 2000.0] {
            let first = first_size(room, share, [MIN_WIDTH; 2]);
            assert!((MIN_WIDTH..=room - MIN_WIDTH).contains(&first), "{room}");
        }
        assert_eq!(first_size(100.0, share, [MIN_WIDTH; 2]), 50.0);
        assert_eq!(first_size(0.0, share, [MIN_WIDTH; 2]), 0.0);
        // Un côté peut demander moins de place que l'autre.
        let first = first_size(850.0, share, [150.0, 570.0]);
        assert!((150.0..=280.0).contains(&first), "{first}");
    }
    assert_eq!(first_size(1000.0, 0.45, [MIN_WIDTH; 2]), 450.0);
}

// RG-138 : une taille retenue redonne exactement la même, même écrite de travers à la main.
#[test]
fn a_kept_size_is_found_again() {
    for size in [0, 1, 333, 450, 1000] {
        let splitter = Splitter::new(Direction::Rows, 0.5).with_size(Some(size));
        assert_eq!(splitter.size(), Some(size));
    }
    let splitter = Splitter::new(Direction::Rows, 0.5).with_size(Some(u16::MAX));
    assert_eq!(splitter.size(), Some(1000));
}

// RG-166 : par défaut, la seconde zone garde sa taille quand la fenêtre grandit. Mon choix l'emporte.
#[test]
fn the_second_side_can_have_a_fixed_size() {
    let mut splitter = Splitter::new(Direction::Rows, 0.5);
    splitter.fit_second(130.0);
    for room in [400.0, 1000.0] {
        assert_eq!(splitter.first(room), room - 130.0);
    }
    assert_eq!(splitter.size(), None);
    let splitter = splitter.with_size(Some(500));
    assert_eq!(splitter.first(1000.0), 500.0);
}
