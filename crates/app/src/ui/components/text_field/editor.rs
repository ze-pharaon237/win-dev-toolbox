//! Le champ quand il est modifiable : celui d'egui, avec ce qui lui manque.

use std::sync::Arc;

use eframe::egui::{Frame, Galley, ScrollArea, TextBuffer, TextEdit, TextStyle, Ui, text::CCursor};

use super::{Colors, Options, Pieces, TextField, colors::job, line_numbers::show_number};
use crate::ui::components::selection::selection_scroll::{Axes, follow_selection};

impl TextField {
    /// Rend vrai si le texte a changé.
    pub(super) fn show_editor(&mut self, ui: &mut Ui, options: &Options<'_>) -> bool {
        // RG-509
        ScrollArea::new([options.keeps_lines, true])
            .id_salt("editor")
            .auto_shrink(false)
            // Sinon, egui impose 64 points et passe par-dessus les messages (RG-138).
            .min_scrolled_height(0.0)
            .show(ui, |ui| {
                // Sinon, egui impose la hauteur d'un bouton, et un champ d'une ligne défile (RG-166).
                ui.spacing_mut().interact_size.y = 0.0;
                let visible = ui.clip_rect();
                self.cut_if_asked(ui);
                self.kept.before_field(ui, options.id);
                let gutter = self.gutter(ui, options);
                // RG-506 : egui remet tout le texte en page à chaque frappe. Des milliers de couleurs la
                // ralentiraient.
                let colors = match options.colors {
                    Colors::Code(_) | Colors::CodeExcept(..) if self.is_large() => Colors::None,
                    colors => colors,
                };
                let editor = if options.is_single_line {
                    TextEdit::singleline(&mut self.text)
                } else {
                    TextEdit::multiline(&mut self.text)
                };
                let read_lines = &mut self.read_lines;
                let mut layouter = |ui: &Ui, text: &dyn TextBuffer, width: f32| {
                    let pieces = read_lines.pieces(ui, colors, text.as_str());
                    let width = if options.keeps_lines {
                        f32::INFINITY
                    } else {
                        width
                    };
                    lay_out(ui, text.as_str(), &pieces, width, options.cuts_anywhere)
                };
                let has_colors = !matches!(options.colors, Colors::None);
                let editor = if options.cuts_anywhere || options.keeps_lines || has_colors {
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
                let axes = if options.keeps_lines {
                    Axes::Both
                } else {
                    Axes::Vertical
                };
                follow_selection(ui, &response, visible, axes);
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
                self.kept.after_field(ui, options.id);
                response.context_menu(|ui| self.editor_menu(ui, options));
                self.kept.after_menu(&response);
                response.changed()
            })
            .inner
    }
}

/// La mise en page d'egui, avec des couleurs. fix-0003 : `cuts_anywhere` lui retire sa préférence pour les
/// signes et les espaces.
fn lay_out(ui: &Ui, text: &str, pieces: &Pieces, width: f32, cuts_anywhere: bool) -> Arc<Galley> {
    let font = TextStyle::Monospace.resolve(ui.style());
    let mut job = job(
        text,
        0..text.len(),
        pieces,
        &font,
        ui.visuals().text_color(),
    );
    job.wrap.max_width = width;
    job.wrap.break_anywhere = cuts_anywhere;
    job.keep_trailing_whitespace = true;
    ui.fonts_mut(|fonts| fonts.layout_job(job))
}
