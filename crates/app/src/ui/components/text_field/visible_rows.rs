//! L'affichage d'un champ, modifiable ou en lecture seule. Seules les rangées visibles sont mises en
//! page : un très gros texte reste fluide et léger (RG-630, RG-631).

use std::{mem, ops::Range, sync::Arc};

use eframe::egui::{
    Galley, IMEPurpose, Label, Margin, Pos2, Rect, Response, ScrollArea, Sense, TextStyle, Ui,
    Vec2, WidgetInfo,
    accesskit::{Action, Role},
    emath::{GuiRounding, TSTransform},
    output::IMEOutput,
    pos2,
    scroll_area::ScrollBarVisibility,
    text::{CCursor, CCursorRange, LayoutJob},
    text_selection::{
        accesskit_text::update_accesskit_for_text_widget,
        visuals::{paint_text_cursor, paint_text_selection},
    },
    vec2,
};

use super::{
    Bubble, Options, Pieces, TextField, bar_width,
    colors::job,
    line_numbers::{count_breaks, show_number},
    rows::{MASK, Rows, Widths, Wrap},
};
use crate::ui::components::selection::selection_scroll::{Axes, follow_selection};

/// RG-509, RG-631 : au-delà, en octets, seule la partie visible d'une rangée est mise en page.
const LONGEST_WHOLE: usize = 1000;
/// Le bout de sélection qui montre qu'un retour à la ligne est pris.
const LINE_BREAK_WIDTH: f32 = 6.0;
/// La place du curseur au bout de la plus longue ligne.
const CURSOR_ROOM: f32 = 2.0;

/// Une rangée mise en page, ou la partie qui s'en voit.
struct LaidRow {
    /// Où commence le texte mis en page, en octets.
    start: usize,
    /// La largeur de ce qui le précède.
    left: f32,
    galley: Arc<Galley>,
}

impl LaidRow {
    /// `place` est en octets, `text` est celui du champ.
    fn x(&self, text: &str, place: usize) -> f32 {
        let end = self.start + self.galley_bytes(text);
        let place = place.clamp(self.start, end);
        let cursor = CCursor::new(text[self.start..place].chars().count());
        self.left + self.galley.pos_from_cursor(cursor).left()
    }

    /// Un texte masqué a autant de points que de lettres, mais pas la même longueur en octets.
    fn galley_bytes(&self, text: &str) -> usize {
        let letters = self.galley.end().index.0;
        let mut places = text[self.start..].char_indices();
        places
            .nth(letters)
            .map_or(text.len() - self.start, |(at, _)| at)
    }
}

impl TextField {
    /// Rend vrai si le texte a changé.
    pub(super) fn show_rows(
        &mut self,
        ui: &mut Ui,
        options: &Options<'_>,
        is_editable: bool,
    ) -> bool {
        let area = ui.available_rect_before_wrap();
        let read_only = (!is_editable).then(|| self.read_only_response(ui, options, area));
        if let Some(summary) = options.summary {
            ui.add(Label::new(summary).selectable(false).truncate());
            return false;
        }
        let gutter = self.gutter(ui, options);
        let is_whole = options.keeps_lines || options.is_single_line;
        let wrap = Wrap {
            width: if is_whole {
                f32::INFINITY
            } else {
                area.width() - gutter.leftf() - bar_width(ui)
            },
            cuts_anywhere: options.cuts_anywhere || options.is_masked,
        };
        let widths = &mut Widths::new(ui, options.is_masked);
        if !self
            .rows
            .as_ref()
            .is_some_and(|rows| rows.fits(wrap, widths))
        {
            self.rows = Some(Rows::new(&self.text, wrap, widths));
        }
        self.refresh_rows(widths);
        let has_focus = ui.memory(|memory| memory.has_focus(options.id));
        let mut has_changed = is_editable && self.replace_if_asked(ui, options);
        self.refresh_rows(widths);
        if is_editable && has_focus {
            has_changed |= self.handle_keyboard(ui, options, widths, area.height());
        }

        // Sorties du champ le temps de l'afficher : la souris a besoin de tout le reste.
        let mut read_lines = mem::take(&mut self.read_lines);
        let pieces = read_lines.pieces(ui, options.colors, &self.text);
        let bars = if options.is_single_line {
            ScrollBarVisibility::AlwaysHidden
        } else {
            ScrollBarVisibility::VisibleWhenNeeded
        };
        ScrollArea::new([is_whole, !options.is_single_line])
            .id_salt("rows")
            .auto_shrink(false)
            .scroll_bar_visibility(bars)
            // Sinon, egui impose 64 points et passe par-dessus les messages (RG-138).
            .min_scrolled_width(0.0)
            .min_scrolled_height(0.0)
            .show_viewport(ui, |ui, viewport| {
                let response = self.show_visible(
                    ui,
                    options,
                    viewport,
                    gutter,
                    &pieces,
                    widths,
                    read_only,
                    has_changed,
                );
                if is_editable {
                    response.context_menu(|ui| self.editor_menu(ui, options));
                    self.is_menu_open = response.context_menu_opened();
                }
            });
        self.read_lines = read_lines;
        has_changed
    }

    fn read_only_response(&mut self, ui: &Ui, options: &Options<'_>, area: Rect) -> Response {
        let response = ui.interact(area, options.id, Sense::click());
        // RG-219 : dès l'appui, comme le champ modifiable. `clicked` attendrait le relâchement, et
        // ignorerait un clic un peu long.
        let is_pressed = ui.input(|input| input.pointer.primary_pressed());
        if response.clicked() || (is_pressed && response.is_pointer_button_down_on()) {
            response.request_focus();
        }
        response.widget_info(|| WidgetInfo::labeled(Role::Document, true, options.title_text));
        response.context_menu(|ui| self.read_only_menu(ui, options));
        response
    }

    pub(super) fn refresh_rows(&mut self, widths: &mut Widths) {
        if let Some(rows) = &mut self.rows {
            rows.refresh(&self.text, widths);
        }
    }

    #[expect(clippy::too_many_arguments, reason = "tout ce qui est affiché")]
    fn show_visible(
        &mut self,
        ui: &mut Ui,
        options: &Options<'_>,
        viewport: Rect,
        gutter: Margin,
        pieces: &Pieces,
        widths: &mut Widths,
        read_only: Option<Response>,
        has_changed: bool,
    ) -> Response {
        let height = self.row_height(ui);
        let (count, longest) = self
            .rows
            .as_ref()
            .map_or((1, 0.0), |rows| (rows.count(), rows.longest));
        let width = gutter.leftf() + longest + CURSOR_ROOM;
        let size = vec2(width, count as f32 * height).max(viewport.size());
        let (_, field) = ui.allocate_space(size);
        let text = field.min + vec2(gutter.leftf(), 0.0);
        let visible = ui.clip_rect();
        let is_editable = read_only.is_none();
        let mut response = match read_only {
            Some(response) => response,
            None => {
                let response = ui.interact(field, options.id, Sense::click_and_drag());
                self.handle_mouse(ui, &response, text, widths);
                let axes = if options.keeps_lines {
                    Axes::Both
                } else {
                    Axes::Vertical
                };
                follow_selection(ui, &response, visible, axes);
                response
            }
        };
        let Some(rows) = &self.rows else {
            return response;
        };
        if mem::take(&mut self.follows_cursor) && is_editable {
            let caret = self.caret(ui, rows, widths);
            ui.scroll_to_rect(caret.translate(text.to_vec2()), None);
        }

        let first = (viewport.top() / height).max(0.0) as usize;
        let last = (viewport.bottom() / height).max(0.0) as usize + 1;
        let shown = first.min(count - 1)..last.min(count);
        let has_focus = is_editable && ui.memory(|memory| memory.has_focus(options.id));
        let has_selection = has_focus || (is_editable && self.is_menu_open);
        self.paint(
            ui,
            options,
            rows,
            shown.clone(),
            text,
            gutter,
            pieces,
            widths,
            has_selection,
        );
        if has_focus && ui.input(|input| input.focused) {
            let caret = self.caret(ui, rows, widths).translate(text.to_vec2());
            let elapsed = ui.input(|input| input.time) - self.acted_at;
            paint_text_cursor(ui, ui.painter(), caret, elapsed);
            // Sans cela, Windows n'envoie ni les emojis de son panneau, ni les autres saisies composées.
            ui.output_mut(|output| {
                output.ime = Some(IMEOutput {
                    purpose: if options.is_masked {
                        IMEPurpose::Password
                    } else {
                        IMEPurpose::Normal
                    },
                    rect: visible,
                    cursor_rect: caret,
                    should_interrupt_composition: false,
                });
            });
        }
        if is_editable {
            if has_changed {
                response.mark_changed();
            }
            response = response.labelled_by(options.title);
            self.describe(ui, &response, options, rows, shown, text, has_focus);
        }
        response
    }

    #[expect(clippy::too_many_arguments, reason = "tout ce qui est affiché")]
    fn paint(
        &self,
        ui: &Ui,
        options: &Options<'_>,
        rows: &Rows,
        shown: Range<usize>,
        text: Pos2,
        gutter: Margin,
        pieces: &Pieces,
        widths: &mut Widths,
        has_selection: bool,
    ) {
        let visible = ui.clip_rect();
        let height = self.row_height(ui);
        let bubbles: Vec<(usize, usize, Bubble)> = (options.bubbles)(&self.text)
            .into_iter()
            .map(|bubble| {
                let [first, last] = [bubble.line_start, bubble.line_end].map(|at| rows.row_at(at));
                (first, last, bubble)
            })
            .collect();
        let selected = self.selection.range();
        let mut number = 1 + count_breaks(&self.text[..rows.start(shown.start)]);
        let columns = [visible.left() - text.x, visible.right() - text.x].map(|x| x.max(0.0));
        for row in shown {
            let laid = self.laid_row(ui, rows, row, columns, pieces, widths);
            let origin = pos2(text.x, text.y + row as f32 * height);
            let at = origin + vec2(laid.left, 0.0);
            let at = at.round_to_pixels(ui.pixels_per_point());
            let end = laid.start + laid.galley_bytes(&self.text);
            let range = rows.range(&self.text, row);
            let mut galley = Arc::clone(&laid.galley);
            if has_selection && !selected.is_empty() {
                let part = selected.start.max(laid.start)..selected.end.min(end);
                if part.start < part.end {
                    let letters = |place| self.text[laid.start..place].chars().count();
                    let [first, last] = [part.start, part.end].map(|at| CCursor::new(letters(at)));
                    let part = CCursorRange::two(first, last);
                    paint_text_selection(&mut galley, ui.visuals(), &part, None);
                }
                let takes_break = (selected.start..selected.end).contains(&range.end)
                    && !rows.is_cut(&self.text, row);
                if takes_break && end == range.end {
                    let corner = at + vec2(laid.galley.size().x, 0.0);
                    let place = Rect::from_min_size(corner, vec2(LINE_BREAK_WIDTH, height));
                    let fill = ui.visuals().selection.bg_fill;
                    ui.painter().rect_filled(place, 0.0, fill);
                }
            }
            let place =
                Rect::from_min_max(origin, pos2(at.x + laid.galley.size().x, origin.y + height));
            ui.painter().galley(at, galley, ui.visuals().text_color());
            if rows.starts_line(&self.text, row) {
                if options.has_numbers {
                    show_number(ui, visible, place, number);
                }
                number += 1;
            }
            for (first, last, bubble) in &bubbles {
                if *first == row {
                    let start = Rect::from_min_max(place.left_top(), place.left_bottom());
                    bubble.show_problem(ui, visible, start, gutter);
                }
                if *last == row {
                    let end = Rect::from_min_max(place.right_top(), place.right_bottom());
                    bubble.show(ui, visible, end);
                }
            }
        }
    }

    /// Pour un lecteur d'écran : le texte, le curseur et ce qui est affiché.
    #[expect(clippy::too_many_arguments, reason = "tout ce qui est affiché")]
    fn describe(
        &self,
        ui: &Ui,
        response: &Response,
        options: &Options<'_>,
        rows: &Rows,
        shown: Range<usize>,
        text: Pos2,
        has_focus: bool,
    ) {
        let role = if options.is_masked {
            Role::PasswordInput
        } else if options.is_single_line {
            Role::TextInput
        } else {
            Role::MultilineTextInput
        };
        let content = |part: &str| {
            if options.is_masked {
                MASK.repeat(part.chars().count())
            } else {
                part.to_owned()
            }
        };
        let visible = rows.start(shown.start)..rows.range(&self.text, shown.end - 1).end;
        response.widget_info(|| {
            let mut info = WidgetInfo::new(role);
            info.enabled = ui.is_enabled();
            // D'un gros texte, seulement ce qui est affiché.
            let is_large = self.is_large();
            let part = if is_large {
                visible.clone()
            } else {
                0..self.text.len()
            };
            info.current_text_value = Some(content(&self.text[part]));
            info
        });
        let is_read = ui.ctx().accesskit_node_builder(options.id, |node| {
            node.set_role(role);
            node.add_action(Action::SetValue);
            node.add_action(Action::ReplaceSelectedText);
        });
        // Une ligne démesurée n'a qu'une partie à l'écran : sa position n'est pas décrite.
        let is_short = visible.len() <= shown.len() * LONGEST_WHOLE;
        if is_read.is_none() || !is_short {
            return;
        }
        // Tout ce qui est affiché, avec un retour à la ligne au bout de chaque rangée coupée.
        let mut whole = String::new();
        let mut places = [0; 2];
        let ends = [self.selection.origin, self.selection.cursor];
        for row in shown.clone() {
            let range = rows.range(&self.text, row);
            if row > shown.start {
                whole.push('\n');
            }
            let before = whole.chars().count();
            for (end, place) in ends.iter().zip(&mut places) {
                if *end >= range.start {
                    let inside = &self.text[range.start..(*end).min(range.end)];
                    *place = before + inside.chars().count();
                }
            }
            whole.push_str(&content(&self.text[range]));
        }
        let font = TextStyle::Monospace.resolve(ui.style());
        let mut job = LayoutJob::simple(whole, font, ui.visuals().text_color(), f32::INFINITY);
        job.keep_trailing_whitespace = true;
        let galley = ui.fonts_mut(|fonts| fonts.layout_job(job));
        let [origin, cursor] = places.map(CCursor::new);
        let range = has_focus.then(|| CCursorRange::two(origin, cursor));
        let top = text.to_vec2() + vec2(0.0, shown.start as f32 * self.row_height(ui));
        let place = TSTransform::from_translation(top);
        update_accesskit_for_text_widget(ui.ctx(), options.id, range, place, &galley);
    }

    pub(super) fn row_height(&self, ui: &Ui) -> f32 {
        ui.text_style_height(&TextStyle::Monospace).max(1.0)
    }

    /// Celle du curseur. Au bout d'une rangée coupée, il est au même endroit du texte qu'au début de la
    /// suivante.
    pub(super) fn cursor_row(&self, rows: &Rows) -> usize {
        let cursor = self.selection.cursor;
        let row = rows.row_at(cursor);
        let is_before = self.is_at_row_end && row > 0 && rows.start(row) == cursor;
        row - usize::from(is_before)
    }

    /// La place du curseur, depuis le coin en haut à gauche du texte.
    pub(super) fn caret(&self, ui: &Ui, rows: &Rows, widths: &mut Widths) -> Rect {
        let row = self.cursor_row(rows);
        let range = rows.range(&self.text, row);
        let cursor = self.selection.cursor.clamp(range.start, range.end);
        let near = if range.len() > LONGEST_WHOLE {
            widths.sum(&self.text[range.start..cursor])
        } else {
            0.0
        };
        let laid = self.laid_row(ui, rows, row, [near; 2], &Pieces::new(), widths);
        let height = self.row_height(ui);
        let corner = pos2(laid.x(&self.text, cursor), row as f32 * height);
        Rect::from_min_size(corner, vec2(0.0, height))
    }

    /// La lettre la plus proche de cette place, et vrai au bout d'une rangée coupée.
    pub(super) fn place_at(
        &self,
        ui: &Ui,
        rows: &Rows,
        at: Vec2,
        widths: &mut Widths,
    ) -> (usize, bool) {
        let row = (at.y / self.row_height(ui)).max(0.0) as usize;
        let row = row.min(rows.count() - 1);
        let laid = self.laid_row(ui, rows, row, [at.x.max(0.0); 2], &Pieces::new(), widths);
        let inside = vec2(at.x - laid.left, laid.galley.size().y / 2.0);
        let letters = laid.galley.cursor_from_pos(inside).index.0;
        let range = rows.range(&self.text, row);
        let rest = &self.text[laid.start..range.end];
        let place = rest.char_indices().nth(letters);
        let place = place.map_or(range.end, |(at, _)| laid.start + at);
        let is_at_row_end = place == range.end && rows.is_cut(&self.text, row);
        (place, is_at_row_end)
    }

    /// Met une rangée en page, ou seulement ce qui s'en voit entre `columns`. egui garde le résultat tant
    /// qu'il est demandé à chaque image : ce qui n'est plus affiché ne prend donc plus de mémoire.
    fn laid_row(
        &self,
        ui: &Ui,
        rows: &Rows,
        row: usize,
        columns: [f32; 2],
        pieces: &Pieces,
        widths: &mut Widths,
    ) -> LaidRow {
        let range = rows.range(&self.text, row);
        let line = &self.text[range.clone()];
        let (part, left) = if line.len() > LONGEST_WHOLE {
            widths.part(line, columns)
        } else {
            (0..line.len(), 0.0)
        };
        let color = ui.visuals().text_color();
        let mut job = if widths.is_masked {
            let mask = MASK.repeat(line[part.clone()].chars().count());
            LayoutJob::simple_singleline(mask, widths.font.clone(), color)
        } else {
            let part = range.start + part.start..range.start + part.end;
            job(&self.text, part, pieces, &widths.font, color)
        };
        job.wrap.max_width = f32::INFINITY;
        // Sinon, l'espace qui vient d'être tapé en fin de ligne ne se verrait pas.
        job.keep_trailing_whitespace = true;
        LaidRow {
            start: range.start + part.start,
            left,
            galley: ui.fonts_mut(|fonts| fonts.layout_job(job)),
        }
    }
}
