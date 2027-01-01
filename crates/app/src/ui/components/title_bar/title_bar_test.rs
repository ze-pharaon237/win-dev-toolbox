use super::*;

// RG-63 : les noms s'affichent tant qu'il reste de quoi attraper la fenêtre.
#[test]
fn names_need_room_for_the_drag_zone() {
    let widths = [120.0, 90.0];
    assert!(all_names_fit(&widths, 210.0 + DRAG_WIDTH));
    assert!(!all_names_fit(&widths, 209.0 + DRAG_WIDTH));
    assert!(all_names_fit(&[], DRAG_WIDTH));
}
