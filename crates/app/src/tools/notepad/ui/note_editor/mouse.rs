//! La souris dans la note (RG-324).

use eframe::egui::{CursorIcon, PointerButton, Pos2, Response, Ui};

use super::{Frame, NoteEditor, scroll::Shown};
use crate::tools::notepad::domain::{editing::Editing, note_text::Place};

/// Au bord, la note défile d'autant plus vite que la souris est loin.
const SCROLL_SHARE: f32 = 0.3;

impl NoteEditor {
    pub(super) fn handle_mouse(
        &mut self,
        ui: &Ui,
        response: &Response,
        frame: &Frame<'_>,
        shown: &[Shown],
        editing: &mut Editing,
    ) {
        if response.hovered() {
            ui.set_cursor_icon(CursorIcon::Text);
        }
        let Some(pointer) = ui.input(|input| input.pointer.latest_pos()) else {
            return;
        };
        let (pressed, right_pressed, shift) = ui.input(|input| {
            let pointer = &input.pointer;
            (
                pointer.button_pressed(PointerButton::Primary),
                pointer.button_pressed(PointerButton::Secondary),
                input.modifiers.shift,
            )
        });
        let is_over = response.contains_pointer();
        if is_over && (pressed || right_pressed) {
            ui.memory_mut(|memory| memory.request_focus(frame.id));
            self.acted_at = ui.input(|input| input.time);
        }
        if is_over && right_pressed {
            // Un clic droit sur la sélection la garde. Ailleurs, il déplace le curseur, comme dans Windows.
            let place = self.place_at(frame, shown, pointer);
            let selection = editing.selection();
            if place < selection.start() || selection.end() < place {
                editing.move_to(place, false);
            }
        } else if response.triple_clicked() {
            editing.select_line(self.place_at(frame, shown, pointer).line);
            self.is_selecting = false;
        } else if response.double_clicked() {
            editing.select_word(self.place_at(frame, shown, pointer));
            self.is_selecting = false;
        } else if is_over && pressed {
            let place = self.place_at(frame, shown, pointer);
            editing.move_to(place, shift);
            self.wanted_x = None;
            self.is_selecting = true;
        } else if self.is_selecting && response.dragged_by(PointerButton::Primary) {
            let place = self.place_at(frame, shown, pointer);
            if place != editing.selection().cursor {
                editing.move_to(place, true);
            }
            self.scroll_from_edge(ui, frame, pointer);
        }
        if !ui.input(|input| input.pointer.primary_down()) {
            self.is_selecting = false;
        }
    }

    /// Une sélection continue au-delà de ce qui est affiché.
    fn scroll_from_edge(&mut self, ui: &Ui, frame: &Frame<'_>, pointer: Pos2) {
        let above = (pointer.y - frame.text.top()).min(0.0);
        let below = (pointer.y - frame.text.bottom()).max(0.0);
        if above + below != 0.0 {
            self.scroll.move_by((above + below) * SCROLL_SHARE);
            ui.ctx().request_repaint();
        }
    }

    /// L'endroit du texte le plus proche de la souris.
    fn place_at(&mut self, frame: &Frame<'_>, shown: &[Shown], pointer: Pos2) -> Place {
        let position = pointer - frame.text.min;
        let after = shown.partition_point(|shown| shown.top <= position.y);
        let Some(nearest) = shown.get(after.saturating_sub(1)) else {
            return Place::default();
        };
        let y = position.y - nearest.top;
        self.place_in(nearest.piece, &nearest.galley, position.x, y)
    }
}
