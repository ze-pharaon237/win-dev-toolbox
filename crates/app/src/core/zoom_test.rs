use super::*;

// RG-685, RG-693 : par pas de 10, sans dépasser, et retour à 100 %.
#[test]
fn a_zoom_stops_at_its_ends() {
    for most in [MOST_APP, MOST_NOTE] {
        let mut zoom = PLAIN;
        let mut count = 0;
        while moved(zoom, ZoomMove::In, most) != zoom {
            zoom = moved(zoom, ZoomMove::In, most);
            count += 1;
        }
        assert_eq!((zoom, count), (most, (most - PLAIN) / 10));
        assert_eq!(moved(zoom, ZoomMove::Reset, most), PLAIN);
        for _ in 0..50 {
            zoom = moved(zoom, ZoomMove::Out, most);
        }
        assert_eq!(zoom, LEAST);
    }
}
