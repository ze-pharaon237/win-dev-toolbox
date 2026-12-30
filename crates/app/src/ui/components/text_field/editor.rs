//! Le champ quand il est modifiable : celui d'egui, avec ce qui lui manque.

use std::sync::Arc;

use eframe::egui::{
    Frame, Galley, ScrollArea, TextBuffer, TextEdit, TextStyle, Ui,
    text::{CCursor, LayoutJob},
};

use super::{Options, TextField, line_numbers::show_number};
use crate::ui::components::selection_scroll::{Axes, follow_selection};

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
                let mut layouter = cut_anywhere;
                let editor = if options.cuts_anywhere {
                    editor.layouter(&mut layouter)
                } else {
                    editor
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
                follow_selection(ui, &response, visible, Axes::Vertical);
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

/// fix-0003 : la mise en page d'egui, sans sa préférence pour les signes et les espaces.
fn cut_anywhere(ui: &Ui, text: &dyn TextBuffer, width: f32) -> Arc<Galley> {
    let font = TextStyle::Monospace.resolve(ui.style());
    let color = ui.visuals().text_color();
    let mut job = LayoutJob::simple(text.as_str().to_owned(), font, color, width);
    job.wrap.break_anywhere = true;
    job.keep_trailing_whitespace = true;
    ui.fonts_mut(|fonts| fonts.layout_job(job))
}
