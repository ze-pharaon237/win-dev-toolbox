//! La barre de défilement de la note, à droite, et celle d'un long bloc de code (RG-669).

use eframe::egui::{Id, Painter, Rect, Sense, Ui, vec2};

use super::{line_layout::LineLayout, scroll::Scroll};
use crate::ui::theme::Color;

pub const WIDTH: f32 = 12.0;
const HANDLE_WIDTH: f32 = 6.0;
/// Assez haute pour être attrapée, même dans une très longue note.
const LEAST_HANDLE: f32 = 28.0;

/// `area` : toute la hauteur visible.
pub fn show(ui: &Ui, id: Id, area: Rect, scroll: &mut Scroll, layout: &mut LineLayout) {
    let place = Rect::from_min_max(area.right_top() - vec2(WIDTH, 0.0), area.right_bottom());
    let heights = (scroll.height(layout), layout.total());
    if let Some(bar) = bar(ui, id.with("scroll_bar"), place, area, heights) {
        bar.paint(ui.painter());
        if let Some(height) = bar.moved_to {
            scroll.jump_to(layout, height);
        }
    }
}

/// Une barre à dessiner.
pub struct Bar {
    /// Là où elle se clique.
    pub place: Rect,
    /// Ce qui doit être caché au-dessus, si elle vient d'être déplacée.
    pub moved_to: Option<f64>,
    handle: Rect,
    color: Color,
}

impl Bar {
    pub fn paint(&self, painter: &Painter) {
        painter
            .with_clip_rect(self.place)
            .rect_filled(self.handle, HANDLE_WIDTH / 2.0, self.color);
    }
}

/// `hidden` est au-dessus de ce qui est affiché, et `total` est la hauteur de tout. Rien si tout est
/// affiché. Rien ne dépasse de `visible`.
pub fn bar(
    ui: &Ui,
    id: Id,
    place: Rect,
    visible: Rect,
    (mut hidden, total): (f64, f64),
) -> Option<Bar> {
    let view = f64::from(place.height());
    // Une zone sans hauteur n'a pas de barre : une fenêtre trop petite arrêtait l'appli.
    if view <= 0.0 || total <= view + 0.5 {
        return None;
    }
    // Un petit bloc a une barre de moins de deux poignées.
    let least = f64::from(LEAST_HANDLE).min(view / 2.0);
    let handle = (view / total * view).max(least);
    let course = view - handle;
    let scrolled = total - view;
    let seen = place.intersect(visible);
    let response = ui.interact(seen, id, Sense::click_and_drag());
    let mut moved = None;
    if let Some(pointer) = response.interact_pointer_pos() {
        // Un clic à côté de la poignée y amène son milieu.
        let height = hidden / scrolled * course;
        let at = f64::from(pointer.y - place.top());
        let is_on_handle = (height..height + handle).contains(&at);
        if response.drag_started() || response.clicked() {
            if !is_on_handle {
                moved = Some((at - handle / 2.0).clamp(0.0, course) / course * scrolled);
            }
        } else if response.dragged() {
            let height = height + f64::from(response.drag_delta().y);
            moved = Some(height.clamp(0.0, course) / course * scrolled);
        }
        hidden = moved.unwrap_or(hidden);
        ui.ctx().request_repaint();
    }
    let top = (hidden / scrolled * course).clamp(0.0, course) as f32;
    let handle = Rect::from_min_size(
        place.left_top() + vec2((WIDTH - HANDLE_WIDTH) / 2.0, top),
        vec2(HANDLE_WIDTH, handle as f32),
    );
    let widgets = &ui.visuals().widgets;
    let is_lit = response.hovered() || response.dragged();
    let look = if is_lit {
        widgets.active
    } else {
        widgets.noninteractive
    };
    Some(Bar {
        place: seen,
        moved_to: moved,
        handle,
        color: look.bg_stroke.color,
    })
}
