//! La souris dans un champ modifiable (RG-632).

use eframe::egui::{CursorIcon, PointerButton, Pos2, Response, Ui};

use super::{
    TextField,
    rows::Widths,
    selection::{self, Selection},
};

impl TextField {
    /// `text` : le coin en haut à gauche du texte, qui défile avec lui.
    pub(super) fn handle_mouse(
        &mut self,
        ui: &Ui,
        response: &Response,
        text: Pos2,
        widths: &mut Widths,
    ) {
        if response.hovered() {
            ui.set_cursor_icon(CursorIcon::Text);
        }
        let (pointer, pressed, right_pressed, down, shift, now) = ui.input(|input| {
            let pointer = &input.pointer;
            (
                pointer.latest_pos(),
                pointer.button_pressed(PointerButton::Primary),
                pointer.button_pressed(PointerButton::Secondary),
                pointer.primary_down(),
                input.modifiers.shift,
                input.time,
            )
        });
        let (Some(pointer), Some(rows)) = (pointer, &self.rows) else {
            return;
        };
        let is_over = response.contains_pointer();
        if is_over && (pressed || right_pressed) {
            ui.memory_mut(|memory| {
                memory.request_focus(response.id);
                // Ce qui était en train d'être composé reste tel quel.
                memory.interrupt_ime();
            });
            self.is_composing = false;
            self.acted_at = now;
        }
        let is_dragging = self.is_selecting && response.dragged_by(PointerButton::Primary);
        let is_multiple = response.double_clicked() || response.triple_clicked();
        if (is_over && (pressed || right_pressed)) || is_dragging || is_multiple {
            let (place, is_at_row_end) = self.place_at(ui, rows, pointer - text, widths);
            let selected = self.selection.range();
            if response.triple_clicked() {
                let line = selection::line_around(&self.text, place);
                self.select(line.start, line.end);
            } else if response.double_clicked() {
                let word = selection::word_around(&self.text, place);
                self.select(word.start, word.end);
            } else if right_pressed {
                // Un clic droit sur la sélection la garde. Ailleurs, il l'enlève, comme dans Windows.
                if !(selected.start..=selected.end).contains(&place) {
                    self.select(place, place);
                }
            } else {
                let origin = if shift || is_dragging {
                    self.selection.origin
                } else {
                    place
                };
                self.select(origin, place);
                self.is_at_row_end = is_at_row_end;
                // Le deuxième clic d'un double-clic ne doit pas défaire le mot en tremblant.
                self.is_selecting = true;
            }
            if is_multiple {
                self.is_selecting = false;
            }
        }
        if !down {
            self.is_selecting = false;
        }
    }

    /// Sans faire défiler : c'est déjà sous la souris.
    fn select(&mut self, origin: usize, cursor: usize) {
        self.selection = Selection { origin, cursor };
        self.is_at_row_end = false;
        self.wanted_x = None;
    }
}
