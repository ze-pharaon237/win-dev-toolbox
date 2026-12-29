use super::*;

// RG-73, RG-75 : l'écart affiché reste vrai jusqu'à la seconde annoncée, et change à cette seconde.
#[test]
fn a_gap_tells_exactly_when_it_changes() {
    let shown = |now, at| {
        let gap = gap(now, at);
        (gap.is_future, gap.count, gap.unit)
    };
    assert_eq!(shown(0, 48 * 60), (true, 48, Unit::Minute));
    assert_eq!(shown(48 * 60, 0), (false, 48, Unit::Minute));
    assert_eq!(shown(5, 5), (false, 0, Unit::Second));
    for distance in [
        0, 1, 59, 60, 61, 119, 3599, 3600, 7199, 86_399, 86_400, 31_535_999, 31_536_000,
    ] {
        for at in [distance, -distance] {
            let change = gap(0, at).changes_in;
            assert!(change >= 1, "{at}");
            assert_eq!(shown(0, at), shown(change - 1, at), "{at}");
            assert_ne!(shown(0, at), shown(change, at), "{at}");
        }
    }
}
