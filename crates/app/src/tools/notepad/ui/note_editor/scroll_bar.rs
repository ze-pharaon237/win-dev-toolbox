//! La barre de défilement de la note, à droite.

use eframe::egui::{Id, Rect, Sense, Ui, vec2};

use super::{line_layout::LineLayout, scroll::Scroll};

pub const WIDTH: f32 = 12.0;
const HANDLE_WIDTH: f32 = 6.0;
/// Assez haute pour être attrapée, même dans une très longue note.
const LEAST_HANDLE: f32 = 28.0;

/// `area` : toute la hauteur visible.
pub fn show(ui: &Ui, id: Id, area: Rect, scroll: &mut Scroll, layout: &mut LineLayout) {
    let view = f64::from(area.height());
    let total = layout.total();
    if total <= view {
        return;
    }
    let bar = Rect::from_min_max(area.right_top() - vec2(WIDTH, 0.0), area.right_bottom());
    let handle = (view / total * view).max(f64::from(LEAST_HANDLE));
    let course = view - handle;
    let hidden = total - view;
    let response = ui.interact(bar, id.with("scroll_bar"), Sense::click_and_drag());
    if let Some(pointer) = response.interact_pointer_pos() {
        // Un clic à côté de la poignée y amène son milieu.
        let height = scroll.height(layout) / hidden * course;
        let at = f64::from(pointer.y - bar.top());
        let is_on_handle = (height..height + handle).contains(&at);
        if response.drag_started() || response.clicked() {
            if !is_on_handle {
                scroll.jump_to(
                    layout,
                    (at - handle / 2.0).clamp(0.0, course) / course * hidden,
                );
            }
        } else if response.dragged() {
            let moved = f64::from(response.drag_delta().y);
            let height = (height + moved).clamp(0.0, course);
            scroll.jump_to(layout, height / course * hidden);
        }
        ui.ctx().request_repaint();
    }
    let top = (scroll.height(layout) / hidden * course).clamp(0.0, course) as f32;
    let shape = Rect::from_min_size(
        bar.left_top() + vec2((WIDTH - HANDLE_WIDTH) / 2.0, top),
        vec2(HANDLE_WIDTH, handle as f32),
    );
    let visuals = ui.style().interact(&response);
    ui.painter()
        .rect_filled(shape, HANDLE_WIDTH / 2.0, visuals.bg_stroke.color);
}
