//! La séparation à tirer entre deux zones (F-37, RG-138).

use eframe::egui::{CursorIcon, Id, Rect, Sense, Ui, pos2};

#[cfg(test)]
#[path = "splitter_test.rs"]
mod splitter_test;

/// Épaisseur d'une séparation, assez large pour être attrapée.
const HANDLE: f32 = 10.0;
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

/// Deux zones et leur séparation. La taille est une part de la place : elle suit la fenêtre.
pub struct Splitter {
    direction: Direction,
    share: f32,
    default_share: f32,
}

impl Splitter {
    pub fn new(direction: Direction, share: f32) -> Self {
        Self {
            direction,
            share,
            default_share: share,
        }
    }

    /// Coupe `area` en deux et gère la souris sur la séparation.
    pub fn show(&mut self, ui: &Ui, id: Id, area: Rect) -> [Rect; 2] {
        // Sans FOCUSABLE : la touche Tab ne s'arrête pas sur la séparation.
        let [_, handle, _] = self.cut(area);
        let response = ui.interact(handle, id, Sense::CLICK | Sense::DRAG);
        let is_columns = self.direction == Direction::Columns;
        if response.double_clicked() {
            self.share = self.default_share;
        } else if response.dragged()
            && let Some(pointer) = response.interact_pointer_pos()
        {
            let (at, total) = if is_columns {
                (pointer.x - area.left(), area.width())
            } else {
                (pointer.y - area.top(), area.height())
            };
            let room = (total - HANDLE).max(1.0);
            let first = first_size(room, (at - HANDLE / 2.0) / room, self.minimum());
            self.share = first / room;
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

    fn minimum(&self) -> f32 {
        match self.direction {
            Direction::Columns => MIN_WIDTH,
            Direction::Rows => MIN_HEIGHT,
        }
    }

    /// La première zone, la séparation et la seconde zone.
    fn cut(&self, area: Rect) -> [Rect; 3] {
        let (min, max) = (area.min, area.max);
        match self.direction {
            Direction::Columns => {
                let room = (area.width() - HANDLE).max(0.0);
                let left = min.x + first_size(room, self.share, MIN_WIDTH);
                [
                    Rect::from_min_max(min, pos2(left, max.y)),
                    Rect::from_min_max(pos2(left, min.y), pos2(left + HANDLE, max.y)),
                    Rect::from_min_max(pos2(left + HANDLE, min.y), max),
                ]
            }
            Direction::Rows => {
                let room = (area.height() - HANDLE).max(0.0);
                let top = min.y + first_size(room, self.share, MIN_HEIGHT);
                [
                    Rect::from_min_max(min, pos2(max.x, top)),
                    Rect::from_min_max(pos2(min.x, top), pos2(max.x, top + HANDLE)),
                    Rect::from_min_max(pos2(min.x, top + HANDLE), max),
                ]
            }
        }
    }
}

/// La taille de la première zone. S'il n'y a pas la place pour deux minimums, chacune a la moitié.
fn first_size(room: f32, share: f32, minimum: f32) -> f32 {
    let minimum = minimum.min(room / 2.0);
    (room * share).clamp(minimum, room - minimum).round()
}
