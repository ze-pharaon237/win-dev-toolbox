//! Le zoom de la note (F-93) : ce qui le demande, et l'endroit lu, qui reste à l'écran.

use eframe::egui::{Event, MouseWheelUnit, Response, Ui};

use super::{NoteEditor, line_layout::Piece, scroll::Shown};
use crate::{core::zoom::ZoomMove, tools::notepad::domain::text::note_text::Place, ui::app_zoom};

/// Un pavé tactile donne des points, et non des crans.
const NOTCH_POINTS: f32 = 40.0;

/// Un morceau affiché à l'image d'avant, depuis le haut de la zone.
struct ShownPlace {
    piece: Piece,
    top: f32,
    bottom: f32,
}

#[derive(Default)]
pub struct Zooming {
    /// Ce que la molette a tourné sans faire encore un cran : certaines donnent des fractions.
    turned: f32,
    /// La hauteur de la souris, si c'est la molette qui vient de zoomer.
    pointer: Option<f32>,
    places: Vec<ShownPlace>,
}

impl Zooming {
    pub fn remember(&mut self, shown: &[Shown]) {
        self.places.clear();
        self.places.extend(shown.iter().map(|shown| ShownPlace {
            piece: shown.piece,
            top: shown.top,
            bottom: shown.bottom,
        }));
    }

    /// Un cran vers l'avant ou vers l'arrière.
    fn turn(&mut self, notches: f32) -> Option<ZoomMove> {
        if notches == 0.0 {
            return None;
        }
        if self.turned * notches < 0.0 {
            self.turned = 0.0;
        }
        self.turned += notches;
        if self.turned.abs() < 1.0 {
            return None;
        }
        self.turned = 0.0;
        Some(if notches > 0.0 {
            ZoomMove::In
        } else {
            ZoomMove::Out
        })
    }
}

impl NoteEditor {
    /// RG-685 : `Ctrl` + molette sur la note, ou les raccourcis si elle a le clavier. `top` : le haut du
    /// texte.
    pub(super) fn asked_zoom(
        &mut self,
        ui: &Ui,
        response: &Response,
        top: f32,
    ) -> Option<ZoomMove> {
        let has_focus = ui.memory(|memory| memory.has_focus(response.id));
        if let Some(zoom) = has_focus.then(|| app_zoom::take_key(ui.ctx())).flatten() {
            return Some(zoom);
        }
        if !response.contains_pointer() {
            return None;
        }
        let zoom = self.zooming.turn(ui.input(|input| {
            let notches = input.events.iter().map(|event| match event {
                Event::MouseWheel {
                    unit,
                    delta,
                    modifiers,
                    ..
                } if modifiers.ctrl => match unit {
                    MouseWheelUnit::Line => delta.y,
                    MouseWheelUnit::Point => delta.y / NOTCH_POINTS,
                    MouseWheelUnit::Page => delta.y.signum(),
                },
                _ => 0.0,
            });
            notches.sum()
        }))?;
        let pointer = ui.input(|input| input.pointer.latest_pos());
        self.zooming.pointer = pointer.map(|pointer| pointer.y - top);
        Some(zoom)
    }

    /// RG-689 : ce qui ne bouge pas quand le zoom vient de changer, et sa nouvelle hauteur. Dans l'ordre : ce
    /// qui est sous la souris, la ligne du curseur si elle est à l'écran, ou le haut de la page.
    pub(super) fn held_place(&mut self, zoom: f32, cursor: Place) -> Option<(Piece, f32)> {
        let before = self.layout.zoom();
        if before == zoom {
            return None;
        }
        let ratio = zoom / before;
        let pointer = self.zooming.pointer.take();
        let places = &self.zooming.places;
        let under = pointer.and_then(|pointer| {
            let mut places = places.iter();
            let place = places.find(|place| (place.top..place.bottom).contains(&pointer))?;
            Some((place.piece, pointer - (pointer - place.top) * ratio))
        });
        under
            .or_else(|| {
                let mut places = places.iter();
                let place = places.find(|place| place.piece.line == cursor.line)?;
                (place.top >= 0.0).then_some((place.piece, place.top))
            })
            .or_else(|| {
                let first = places.first()?;
                Some((first.piece, first.top * ratio))
            })
    }
}
