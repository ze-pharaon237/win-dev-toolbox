use super::*;

/// La direction de la zone la plus en avant à cet endroit.
fn direction_at(x: f32, y: f32) -> Option<ResizeDirection> {
    let window = Rect::from_min_max(Pos2::ZERO, pos2(900.0, 600.0));
    edges(window)
        .into_iter()
        .rev()
        .find(|(zone, ..)| zone.contains(pos2(x, y)))
        .map(|(_, direction, _)| direction)
}

// RG-64 : chaque bord et chaque coin redimensionne dans sa direction, le contenu reste libre.
#[test]
fn edges_and_corners_give_the_right_direction() {
    use ResizeDirection::*;

    for (x, y, expected) in [
        (450.0, 1.0, Some(North)),
        (450.0, 599.0, Some(South)),
        (1.0, 300.0, Some(West)),
        (899.0, 300.0, Some(East)),
        (1.0, 1.0, Some(NorthWest)),
        (899.0, 1.0, Some(NorthEast)),
        (1.0, 599.0, Some(SouthWest)),
        (899.0, 599.0, Some(SouthEast)),
        (450.0, 300.0, None),
        (450.0, 20.0, None),
    ] {
        assert_eq!(direction_at(x, y), expected, "{x}, {y}");
    }
}
