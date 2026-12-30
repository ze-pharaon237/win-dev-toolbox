use std::collections::HashSet;

use super::*;

// RG-370, RG-387 : deux boutons n'ont jamais le même raccourci, et les gestes habituels d'un texte
// restent libres avec `Ctrl` (RG-397).
#[test]
fn every_shortcut_is_unique_and_free() {
    let mut seen = HashSet::new();
    for shortcut in Shortcut::ALL {
        let (letter, has_shift) = (shortcut.letter(), shortcut.has_shift());
        assert!(seen.insert((letter, has_shift)), "{shortcut:?}");
        assert!(!"ACXVZY".contains(letter), "{shortcut:?}");
        // Pris par les prochaines livraisons.
        assert!(!"NKFS".contains(letter), "{shortcut:?}");
        assert_eq!(Shortcut::find(letter, has_shift), Some(shortcut));
    }
}

// RG-372, RG-397
#[test]
fn alt_gr_is_never_the_held_key() {
    for (key, alt, ctrl, expected) in [
        (HeldKey::Alt, true, false, true),
        (HeldKey::Alt, true, true, false),
        (HeldKey::Alt, false, true, false),
        (HeldKey::Ctrl, false, true, true),
        (HeldKey::Ctrl, true, true, false),
        (HeldKey::Ctrl, true, false, false),
        (HeldKey::Off, true, false, false),
        (HeldKey::Off, false, true, false),
    ] {
        assert_eq!(key.is_held(alt, ctrl), expected, "{key:?} {alt} {ctrl}");
    }
}
