//! Fait défiler un texte quand la souris sort de sa zone pendant une sélection (RG-154, RG-296).

use eframe::egui::{PointerButton, Rect, Response, Ui, Vec2, style::ScrollAnimation, vec2};

/// En points par seconde.
const START: f32 = 60.0;
/// Ce qui s'ajoute pour chaque point entre la souris et le bord de la zone.
const GAIN: f32 = 30.0;
const LIMIT: f32 = 3000.0;

/// Les sens dans lesquels la zone défile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axes {
    Vertical,
    Both,
}

/// À appeler dans la zone défilante. egui étend la sélection jusqu'à la souris, mais ne fait défiler
/// que pour le clavier. `visible` est la partie du texte à l'écran.
pub fn follow_selection(ui: &Ui, response: &Response, visible: Rect, axes: Axes) {
    if !response.dragged_by(PointerButton::Primary) {
        return;
    }
    let Some(pointer) = ui.input(|input| input.pointer.latest_pos()) else {
        return;
    };
    let x = match axes {
        Axes::Vertical => 0.0,
        Axes::Both => speed(pointer.x, visible.left(), visible.right()),
    };
    let speed = vec2(x, speed(pointer.y, visible.top(), visible.bottom()));
    if speed == Vec2::ZERO {
        return;
    }
    let elapsed = ui.input(|input| input.stable_dt).min(0.1);
    ui.scroll_with_delta_animation(-speed * elapsed, ScrollAnimation::none());
    // Le défilement continue même si la souris ne bouge plus.
    ui.ctx().request_repaint();
}

/// Nulle entre les deux bords, puis plus rapide quand la souris s'éloigne.
fn speed(pointer: f32, start: f32, end: f32) -> f32 {
    let beyond = (pointer - start).min(0.0) + (pointer - end).max(0.0);
    if beyond == 0.0 {
        return 0.0;
    }
    beyond.signum() * (START + GAIN * beyond.abs()).min(LIMIT)
}
