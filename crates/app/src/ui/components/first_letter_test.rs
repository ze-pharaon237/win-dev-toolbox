use eframe::egui::Key;

use super::next;

const NAMES: [&str; 6] = ["Batch", "Java", "JavaScript", "json", "2 espaces", "Shell"];

// RG-449 : le premier, puis les suivants, puis de nouveau le premier.
#[test]
fn a_letter_goes_from_one_name_to_the_next() {
    let names = || NAMES.into_iter();
    assert_eq!(next(names(), None, Key::J), Some(1));
    assert_eq!(next(names(), Some(0), Key::J), Some(1));
    assert_eq!(next(names(), Some(1), Key::J), Some(2));
    assert_eq!(next(names(), Some(2), Key::J), Some(3));
    assert_eq!(next(names(), Some(3), Key::J), Some(1));
    assert_eq!(next(names(), Some(4), Key::B), Some(0));
    assert_eq!(next(names(), None, Key::Num2), Some(4));
}

#[test]
fn another_key_goes_nowhere() {
    for key in [Key::Z, Key::ArrowDown, Key::Enter, Key::Space, Key::F2] {
        assert_eq!(next(NAMES.into_iter(), Some(1), key), None, "{key:?}");
    }
}
