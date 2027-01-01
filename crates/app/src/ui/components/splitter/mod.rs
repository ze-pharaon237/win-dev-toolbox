//! La séparation à tirer entre deux zones (F-37, RG-138).

use eframe::egui::{CursorIcon, Id, Rect, Sense, Ui, pos2};

#[cfg(test)]
#[path = "splitter_test.rs"]
mod splitter_test;

/// Épaisseur d'une séparation, assez large pour être attrapée.
pub const HANDLE: f32 = 10.0;
/// RG-138 : aucun bloc ne peut disparaître.
const MIN_WIDTH: f32 = 280.0;
const MIN_HEIGHT: f32 = 120.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// L'un à côté de l'autre.
    Columns,
    /// L'un au-dessus de l'autre.
    Rows,
}

/// Deux zones et leur séparation. Une taille choisie est une part de la place : elle suit la fenêtre.
pub struct Splitter {
    direction: Direction,
    /// Mon choix. `None` : la taille par défaut.
    share: Option<f32>,
    default_share: f32,
    /// Par défaut, la seconde zone a cette taille en points, et la première prend le reste.
    second_size: Option<f32>,
    /// Celui de chaque zone, en points.
    minimums: [f32; 2],
    /// RG-510 : la largeur que la première zone garde, si la seconde a encore son minimum.
    wanted_first: f32,
    /// RG-590 : la première zone garde sa largeur en points quand la fenêtre change. `share` et
    /// `default_share` sont alors des points.
    is_in_points: bool,
    /// RG-590 : la part d'une version précédente, à changer en points dès que la place est connue.
    old_share: Option<f32>,
}

impl Splitter {
    pub fn new(direction: Direction, default_share: f32) -> Self {
        let minimum = match direction {
            Direction::Columns => MIN_WIDTH,
            Direction::Rows => MIN_HEIGHT,
        };
        Self {
            direction,
            share: None,
            default_share,
            second_size: None,
            minimums: [minimum; 2],
            wanted_first: 0.0,
            is_in_points: false,
            old_share: None,
        }
    }

    /// RG-590
    pub fn in_points(mut self, default: f32) -> Self {
        self.is_in_points = true;
        self.default_share = default;
        self
    }

    pub fn with_minimums(mut self, minimums: [f32; 2]) -> Self {
        self.minimums = minimums;
        self
    }

    /// RG-138 : la taille retenue d'une ouverture à l'autre, en millièmes.
    pub fn with_size(mut self, size: Option<u16>) -> Self {
        self.share = size.map(|size| {
            if self.is_in_points {
                f32::from(size)
            } else {
                f32::from(size.min(1000)) / 1000.0
            }
        });
        self
    }

    /// RG-590 : la taille retenue par une version précédente, en millièmes. Un choix en points l'emporte.
    pub fn with_old_size(mut self, size: Option<u16>) -> Self {
        self.old_share = size.map(|size| f32::from(size.min(1000)) / 1000.0);
        self
    }

    pub fn size(&self) -> Option<u16> {
        // Une part est toujours entre 0 et 1.
        let unit = if self.is_in_points { 1.0 } else { 1000.0 };
        self.share.map(|share| (share * unit).round() as u16)
    }

    /// Ce que la seconde zone occupe tant que je ne tire pas la séparation.
    pub fn fit_second(&mut self, size: f32) {
        self.second_size = Some(size);
    }

    /// RG-510 : la première zone ne descend sous cette taille que si la place manque.
    pub fn keep_first(&mut self, size: f32) {
        self.wanted_first = size;
    }

    fn minimums(&self, room: f32) -> [f32; 2] {
        let [first, second] = self.minimums;
        [first.max(self.wanted_first.min(room - second)), second]
    }

    /// La taille de la première zone.
    fn first(&self, room: f32) -> f32 {
        let share = match (self.share, self.second_size) {
            (Some(share), _) => share,
            (None, Some(second)) => (room - second) / room.max(1.0),
            (None, None) => self.default_share,
        };
        let share = if self.is_in_points {
            share / room.max(1.0)
        } else {
            share
        };
        first_size(room, share, self.minimums(room))
    }

    /// Coupe `area` en deux et gère la souris sur la séparation.
    pub fn show(&mut self, ui: &Ui, id: Id, area: Rect) -> [Rect; 2] {
        if let Some(share) = self.old_share.take()
            && self.share.is_none()
        {
            let room = (area.width() - HANDLE).max(0.0);
            self.share = Some(first_size(room, share, self.minimums(room)));
        }
        // Sans FOCUSABLE : la touche Tab ne s'arrête pas sur la séparation.
        let [_, handle, _] = self.cut(area);
        let response = ui.interact(handle, id, Sense::CLICK | Sense::DRAG);
        let is_columns = self.direction == Direction::Columns;
        if response.double_clicked() {
            self.share = None;
        } else if response.dragged()
            && let Some(pointer) = response.interact_pointer_pos()
        {
            let (at, total) = if is_columns {
                (pointer.x - area.left(), area.width())
            } else {
                (pointer.y - area.top(), area.height())
            };
            let room = (total - HANDLE).max(1.0);
            let first = first_size(room, (at - HANDLE / 2.0) / room, self.minimums(room));
            self.share = Some(if self.is_in_points {
                first
            } else {
                first / room
            });
        }
        if response.hovered() || response.dragged() {
            ui.ctx().set_cursor_icon(if is_columns {
                CursorIcon::ResizeHorizontal
            } else {
                CursorIcon::ResizeVertical
            });
            let stroke = ui.visuals().widgets.hovered.bg_stroke;
            if is_columns {
                ui.painter()
                    .vline(handle.center().x, handle.y_range(), stroke);
            } else {
                ui.painter()
                    .hline(handle.x_range(), handle.center().y, stroke);
            }
        }
        let [first, _, second] = self.cut(area);
        [first, second]
    }

    /// La première zone, la séparation et la seconde zone.
    fn cut(&self, area: Rect) -> [Rect; 3] {
        let (min, max) = (area.min, area.max);
        match self.direction {
            Direction::Columns => {
                let room = (area.width() - HANDLE).max(0.0);
                let left = min.x + self.first(room);
                [
                    Rect::from_min_max(min, pos2(left, max.y)),
                    Rect::from_min_max(pos2(left, min.y), pos2(left + HANDLE, max.y)),
                    Rect::from_min_max(pos2(left + HANDLE, min.y), max),
                ]
            }
            Direction::Rows => {
                let room = (area.height() - HANDLE).max(0.0);
                let top = min.y + self.first(room);
                [
                    Rect::from_min_max(min, pos2(max.x, top)),
                    Rect::from_min_max(pos2(min.x, top), pos2(max.x, top + HANDLE)),
                    Rect::from_min_max(pos2(min.x, top + HANDLE), max),
                ]
            }
        }
    }
}

/// La taille de la première zone. S'il n'y a pas la place pour les deux minimums, ils se la partagent.
fn first_size(room: f32, share: f32, [first, second]: [f32; 2]) -> f32 {
    let scale = (room / (first + second)).min(1.0);
    // Pas `clamp` : il refuse des bornes qu'un arrondi aurait inversées.
    let size = (room * share).max(first * scale);
    size.min(room - second * scale).round()
}
