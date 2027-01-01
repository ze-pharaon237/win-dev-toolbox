//! Là où la note affichée touche la page, comme un onglet : le même fond, et des coins arrondis (RG-576,
//! fix-0014).

use std::f32::consts::FRAC_PI_2;

use eframe::egui::{Mesh, Painter, Pos2, Rect, Shape, Ui, pos2, vec2};

use super::note_row::RADIUS;

const ARC_STEPS: u8 = 8;

/// La note affichée, dans la liste.
#[derive(Clone, Copy)]
pub struct ShownNote {
    /// Ce qui en est visible.
    place: Rect,
    /// En haut puis en bas : la liste a pu défiler, et cacher un bord.
    shows_edges: [bool; 2],
}

impl ShownNote {
    /// `None` s'il n'en reste presque rien à l'écran.
    pub fn new(row: Rect, place: Rect) -> Option<Self> {
        let shows_edges = [row.top() == place.top(), row.bottom() == place.bottom()];
        (place.height() > 2.0).then_some(Self { place, shows_edges })
    }

    /// `page` : le bord gauche de la page, déjà dessinée.
    pub fn join(self, ui: &Ui, page: f32) {
        let [min, max] = [
            pos2(page - 1.0, self.place.top() + 1.0),
            pos2(page + 1.5, self.place.bottom() - 1.0),
        ];
        let fill = ui.visuals().window_fill;
        let painter = ui.painter();
        painter.rect_filled(Rect::from_min_max(min, max), 0.0, fill);
        let [shows_top, shows_bottom] = self.shows_edges;
        if shows_top {
            round_corner(ui, painter, pos2(page, self.place.top()), -1.0);
        }
        if shows_bottom {
            round_corner(ui, painter, pos2(page, self.place.bottom()), 1.0);
        }
    }
}

/// Le coin entre un bord de la note et celui de la page. `outward` : vers le haut (-1) ou vers le bas (1).
fn round_corner(ui: &Ui, painter: &Painter, corner: Pos2, outward: f32) {
    let radius = f32::from(RADIUS);
    // Les deux bordures ont un pixel, dans leur cadre : ceci est le milieu de leur trait.
    let middle = corner + vec2(0.5, -0.5 * outward);
    let center = middle + vec2(-radius, radius * outward);
    let arc = (0..=ARC_STEPS).map(|step| {
        let (sin, cos) = (FRAC_PI_2 * f32::from(step) / f32::from(ARC_STEPS)).sin_cos();
        center + radius * vec2(cos, -sin * outward)
    });
    let arc: Vec<Pos2> = arc.collect();

    // Entre l'arc et le coin : le fond de la page, par-dessus les deux bordures à angle droit.
    let fill = ui.visuals().window_fill;
    let mut inside = Mesh::default();
    inside.colored_vertex(middle + vec2(1.0, -0.5 * outward), fill);
    // Du bord droit de la bordure de la page au bord intérieur de celle de la note.
    let first = arc[0] + vec2(1.0, 0.0);
    let last = arc[arc.len() - 1] + vec2(0.0, -0.5 * outward);
    let around = [first].into_iter().chain(arc.iter().copied()).chain([last]);
    for (index, point) in (1..).zip(around) {
        inside.colored_vertex(point, fill);
        if index > 1 {
            inside.add_triangle(0, index - 1, index);
        }
    }
    painter.add(inside);
    let edge = ui.visuals().widgets.noninteractive.bg_stroke;
    painter.add(Shape::line(arc, edge));
}
