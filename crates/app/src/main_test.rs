use super::*;

// RG-04 : ouverture en 1100 × 720, redimensionnable, jamais sous 900 × 600.
#[test]
fn window_opens_at_1100x720_and_stops_at_900x600() {
    let viewport = viewport();
    assert_eq!(viewport.inner_size, Some(egui::vec2(1100.0, 720.0)));
    assert_eq!(viewport.min_inner_size, Some(egui::vec2(900.0, 600.0)));
    assert_ne!(viewport.resizable, Some(false));
}
