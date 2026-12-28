//! Le champ en lecture seule. Seules les lignes visibles sont mises en page : un très gros texte
//! reste fluide (ADR 0017).

use eframe::egui::{
    FontSelection, Frame, Label, Rect, RichText, ScrollArea, Sense, TextStyle, Ui, WidgetInfo,
    accesskit::Role,
};

use super::{
    Options, TextField,
    line_numbers::{count_breaks, show_number},
};

#[cfg(test)]
#[path = "read_only_view_test.rs"]
mod read_only_view_test;

/// RG-86 : le même point que celui du champ modifiable d'egui.
const MASK: &str = "•";

/// Les lignes de la lecture seule, coupées à la largeur du champ.
pub struct Rows {
    revision: u64,
    columns: usize,
    /// Où commence chaque ligne, en octets.
    starts: Vec<usize>,
}

impl TextField {
    pub(super) fn show_rows(&mut self, ui: &mut Ui, options: &Options<'_>) {
        let area = ui.available_rect_before_wrap();
        let response = ui.interact(area, options.id, Sense::click());
        // RG-219 : dès l'appui, comme le champ modifiable. `clicked` attendrait le relâchement, et
        // ignorerait un clic un peu long.
        let is_pressed = ui.input(|input| input.pointer.primary_pressed());
        if response.clicked() || (is_pressed && response.is_pointer_button_down_on()) {
            response.request_focus();
        }
        response.widget_info(|| WidgetInfo::labeled(Role::Document, true, options.title_text));
        response.context_menu(|ui| self.read_only_menu(ui, options));
        if let Some(summary) = options.summary {
            ui.add(Label::new(summary).selectable(false).truncate());
            return;
        }

        let font = FontSelection::from(TextStyle::Monospace).resolve(ui.style());
        let letter = ui.fonts_mut(|fonts| fonts.glyph_width(&font, '0')).max(1.0);
        let bar = ui.spacing().scroll.bar_width + ui.spacing().scroll.bar_inner_margin;
        let gutter = self.gutter(ui, options);
        let room = area.width() - bar - gutter.leftf();
        let columns = ((room / letter) as usize).max(1);
        let is_ready = self
            .rows
            .as_ref()
            .is_some_and(|rows| rows.revision == self.revision && rows.columns == columns);
        if !is_ready {
            self.rows = Some(Rows {
                revision: self.revision,
                columns,
                starts: cut_rows(&self.text, columns),
            });
        }
        let Some(Rows { starts, .. }) = &self.rows else {
            return;
        };

        let bubbles: Vec<_> = (options.bubbles)(&self.text)
            .into_iter()
            .map(|bubble| {
                let row = |at| starts.partition_point(|start| *start <= at) - 1;
                (row(bubble.line_start), row(bubble.line_end), bubble)
            })
            .collect();
        ui.spacing_mut().item_spacing.y = 0.0;
        let height = ui.text_style_height(&TextStyle::Monospace);
        ScrollArea::vertical()
            .id_salt("rows")
            .auto_shrink(false)
            .min_scrolled_height(0.0)
            .show_rows(ui, height, starts.len(), |ui, visible| {
                let mut number = 1 + count_breaks(&self.text[..starts[visible.start]]);
                for row in visible {
                    let start = starts[row];
                    let starts_line = start == 0 || self.text[..start].ends_with('\n');
                    let end = starts.get(row + 1).copied().unwrap_or(self.text.len());
                    let line = self.text[start..end].trim_end_matches(['\r', '\n']);
                    let text = if options.is_masked {
                        MASK.repeat(line.chars().count())
                    } else {
                        line.to_owned()
                    };
                    let label = Label::new(RichText::new(text).monospace());
                    let frame = Frame::NONE.inner_margin(gutter);
                    let place = frame
                        .show(ui, |ui| ui.add(label.selectable(false).extend()).rect)
                        .inner;
                    if options.has_numbers && starts_line {
                        show_number(ui, ui.clip_rect(), place, number);
                    }
                    number += usize::from(self.text[start..end].ends_with('\n'));
                    for (first, last, bubble) in &bubbles {
                        if *first == row {
                            let start = Rect::from_min_max(place.left_top(), place.left_bottom());
                            bubble.show_problem(ui, ui.clip_rect(), start, gutter);
                        }
                        if *last == row {
                            let end = Rect::from_min_max(place.right_top(), place.right_bottom());
                            bubble.show(ui, ui.clip_rect(), end);
                        }
                    }
                }
            });
    }
}

/// Coupe à chaque retour à la ligne, et tous les `columns` caractères.
fn cut_rows(text: &str, columns: usize) -> Vec<usize> {
    let mut starts = vec![0];
    let mut length = 0;
    for (at, letter) in text.char_indices() {
        if letter == '\n' {
            starts.push(at + 1);
            length = 0;
            continue;
        }
        if length == columns {
            starts.push(at);
            length = 0;
        }
        length += 1;
    }
    starts
}
