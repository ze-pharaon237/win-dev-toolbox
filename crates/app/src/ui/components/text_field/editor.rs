//! Le champ quand il est modifiable : celui d'egui, avec ce qui lui manque.

use eframe::egui::{
    Frame, PointerButton, Rect, Response, ScrollArea, TextEdit, TextStyle, Ui,
    style::ScrollAnimation, text::CCursor, vec2,
};

use super::{Options, TextField, line_numbers::show_number};

/// RG-154 : vitesse du défilement pendant une sélection, en points par seconde.
const SCROLL_START: f32 = 60.0;
/// Ce qui s'ajoute pour chaque point entre le curseur et le bord du champ.
const SCROLL_GAIN: f32 = 30.0;
const SCROLL_LIMIT: f32 = 3000.0;

impl TextField {
    /// Rend vrai si le texte a changé.
    pub(super) fn show_editor(&mut self, ui: &mut Ui, options: &Options<'_>) -> bool {
        ScrollArea::vertical()
            .id_salt("editor")
            .auto_shrink(false)
            // Sinon, egui impose 64 points et passe par-dessus les messages (RG-138).
            .min_scrolled_height(0.0)
            .show(ui, |ui| {
                // Sinon, egui impose la hauteur d'un bouton, et un champ d'une ligne défile (RG-166).
                ui.spacing_mut().interact_size.y = 0.0;
                let visible = ui.clip_rect();
                self.prepare_menu(ui, options.id);
                let gutter = self.gutter(ui, options);
                let editor = if options.is_single_line {
                    TextEdit::singleline(&mut self.text)
                } else {
                    TextEdit::multiline(&mut self.text)
                };
                let output = editor
                    .id(options.id)
                    .font(TextStyle::Monospace)
                    .password(options.is_masked)
                    // Quatre par défaut : un petit champ défilerait pour rien.
                    .desired_rows(1)
                    .frame(Frame::NONE.inner_margin(gutter))
                    .desired_width(f32::INFINITY)
                    .min_size(ui.available_size())
                    .show(ui);
                let response = output.response.response.labelled_by(options.title);
                scroll_while_selecting(ui, &response, visible);
                let place = |at: usize| {
                    let index = self.text[..at].chars().count();
                    let cursor = output.galley.pos_from_cursor(CCursor::new(index));
                    cursor.translate(output.galley_pos.to_vec2())
                };
                if options.has_numbers {
                    let mut number = 1;
                    let mut starts_line = true;
                    for row in &output.galley.rows {
                        let row_place = row.rect().translate(output.galley_pos.to_vec2());
                        if starts_line && row_place.y_range().intersects(visible.y_range()) {
                            show_number(ui, visible, row_place, number);
                        }
                        starts_line = row.ends_with_newline;
                        number += usize::from(starts_line);
                    }
                }
                for bubble in (options.bubbles)(&self.text) {
                    let start = place(bubble.line_start);
                    bubble.show_problem(ui, visible, start, gutter);
                    bubble.show(ui, visible, place(bubble.line_end));
                }
                self.keep_selection(ui, options.id);
                response.context_menu(|ui| self.editor_menu(ui, options));
                self.is_menu_open = response.context_menu_opened();
                response.changed()
            })
            .inner
    }
}

/// RG-154 : egui étend la sélection jusqu'à la souris, mais ne fait défiler que pour le clavier.
fn scroll_while_selecting(ui: &Ui, response: &Response, visible: Rect) {
    if !response.dragged_by(PointerButton::Primary) {
        return;
    }
    let Some(pointer) = ui.input(|input| input.pointer.latest_pos()) else {
        return;
    };
    let beyond = if pointer.y < visible.top() {
        pointer.y - visible.top()
    } else {
        (pointer.y - visible.bottom()).max(0.0)
    };
    if beyond == 0.0 {
        return;
    }
    let speed = (SCROLL_START + SCROLL_GAIN * beyond.abs()).min(SCROLL_LIMIT);
    let elapsed = ui.input(|input| input.stable_dt).min(0.1);
    let step = vec2(0.0, -beyond.signum() * speed * elapsed);
    ui.scroll_with_delta_animation(step, ScrollAnimation::none());
    // Le défilement continue même si la souris ne bouge plus.
    ui.ctx().request_repaint();
}
