//! Un champ de texte : modifiable, ou en lecture seule quand il est trop gros (RG-125, RG-143).
//! En lecture seule, seules les lignes visibles sont mises en page (ADR 0017).

use std::ops::Range;

use eframe::egui::{
    Context, Event, FontSelection, Frame, Id, Label, Margin, PointerButton, Rect, Response,
    RichText, ScrollArea, Sense, StrokeKind, TextEdit, TextStyle, Ui, WidgetInfo,
    accesskit::Role,
    style::ScrollAnimation,
    text::{CCursor, CCursorRange},
    text_edit::TextEditState,
    vec2,
};

use self::marks::{bubbles, count_breaks, show_number};
use super::{
    dates::{DateMark, DateValue},
    texts::{KILOBYTE, Texts},
};

mod marks;
mod menu;

#[cfg(test)]
#[path = "field_test.rs"]
mod field_test;

/// RG-125 : au-delà, un texte s'ouvre en lecture seule.
pub const EDIT_LIMIT: usize = 250 * KILOBYTE;

const PADDING: Margin = Margin::same(8);
const RADIUS: u8 = 6;
/// RG-154 : vitesse du défilement pendant une sélection, en points par seconde.
const SCROLL_START: f32 = 60.0;
/// Ce qui s'ajoute pour chaque point entre le curseur et le bord du champ.
const SCROLL_GAIN: f32 = 30.0;
const SCROLL_LIMIT: f32 = 3000.0;

/// D'où vient un changement : un JSON collé est mis en forme, pas un JSON tapé (RG-113).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    Typed,
    Pasted,
}

#[derive(Default)]
pub struct TextField {
    text: String,
    /// Augmente à chaque changement : les lignes de la lecture seule sont alors recalculées.
    revision: u64,
    rows: Option<Rows>,
    /// RG-155 : le nombre de retours à la ligne.
    line_breaks: usize,
    /// RG-143, RG-150 : mon choix avec le cadenas. Sans choix, la taille décide (RG-125).
    is_locked: Option<bool>,
    /// Le dernier collage a remplacé tout le texte.
    pub was_replaced: bool,
    /// RG-100 : le dernier collage a été refusé.
    pub too_long: bool,
    /// RG-149 : la sélection à garder tant que le bouton droit est enfoncé ou le menu ouvert.
    kept_selection: Option<CCursorRange>,
    is_menu_open: bool,
    /// RG-149 : le clavier revient au champ à l'image qui suit un choix dans le menu.
    takes_focus: bool,
    /// RG-149 : « Couper » choisi dans le menu, fait à l'image suivante.
    cuts: bool,
}

/// Les lignes de la lecture seule, coupées à la largeur du champ.
struct Rows {
    revision: u64,
    columns: usize,
    /// Où commence chaque ligne, en octets.
    starts: Vec<usize>,
}

pub struct Options<'a> {
    pub id: Id,
    /// Le titre du bloc.
    pub title: Id,
    pub title_text: &'a str,
    /// RG-72 : pas modifiable, mais on peut coller un autre texte à la place.
    pub read_only: bool,
    pub texts: &'a Texts,
    /// Taille maximale d'un texte collé, en octets.
    pub limit: usize,
    /// RG-155 : numéros de ligne à gauche.
    pub has_numbers: bool,
    /// RG-128 : garde une place devant chaque ligne pour l'icône d'une date non valable.
    pub has_icons: bool,
    pub dates: &'a [DateMark],
    pub describe_date: &'a dyn Fn(DateValue) -> String,
}

impl TextField {
    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn is_blank(&self) -> bool {
        self.text.trim_start().is_empty()
    }

    pub fn is_large(&self) -> bool {
        self.text.len() > EDIT_LIMIT
    }

    /// RG-125, RG-150
    pub fn is_locked(&self) -> bool {
        self.is_locked.unwrap_or_else(|| self.is_large())
    }

    pub fn toggle_lock(&mut self) {
        self.is_locked = Some(!self.is_locked());
    }

    /// RG-143 : le choix est redemandé.
    pub fn forget_lock(&mut self) {
        self.is_locked = None;
    }

    /// RG-98 : vide le champ, historique d'annulation compris.
    pub fn erase(&mut self, ctx: &Context, id: Id) {
        *self = Self::default();
        TextEdit::store_state(ctx, id, TextEditState::default());
    }

    pub fn set(&mut self, text: String) {
        if self.text != text {
            self.text = text;
            self.touch();
        }
    }

    fn touch(&mut self) {
        self.revision += 1;
        self.line_breaks = count_breaks(&self.text);
        // La mémoire d'un gros texte remplacé est rendue tout de suite.
        self.rows = None;
    }

    /// Affiche le champ dans toute la place restante.
    pub fn show(&mut self, ui: &mut Ui, options: &Options<'_>) -> Option<Change> {
        let is_read_only = |field: &Self| options.read_only || field.is_locked();
        // Pas pendant le clic lui-même : egui retire le clavier au champ quand on clique ailleurs.
        if self.takes_focus && !ui.input(|input| input.pointer.any_click()) {
            self.takes_focus = false;
            ui.memory_mut(|memory| memory.request_focus(options.id));
        }
        let paste = self.take_paste(ui, options, is_read_only(self));
        let has_focus = ui.memory(|memory| memory.has_focus(options.id));
        let widgets = &ui.visuals().widgets;
        let stroke = if has_focus {
            widgets.active.bg_stroke
        } else {
            widgets.inactive.bg_stroke
        };
        let area = ui.available_rect_before_wrap();
        ui.painter()
            .rect_filled(area, RADIUS, ui.visuals().extreme_bg_color);
        ui.painter()
            .rect_stroke(area, RADIUS, stroke, StrokeKind::Inside);
        let changed = Frame::new()
            .inner_margin(PADDING)
            .show(ui, |ui| {
                if is_read_only(self) {
                    self.show_rows(ui, options);
                    false
                } else {
                    self.show_editor(ui, options)
                }
            })
            .inner;
        if changed {
            self.touch();
            self.too_long = false;
        }
        match paste {
            Paste::Applied => Some(Change::Pasted),
            Paste::LeftToEditor if changed => Some(Change::Pasted),
            _ => changed.then_some(Change::Typed),
        }
    }

    /// Un collage est contrôlé avant d'atteindre le champ : un texte trop gros n'est jamais mis en
    /// page, même une fois.
    fn take_paste(&mut self, ui: &Ui, options: &Options<'_>, is_read_only: bool) -> Paste {
        if !ui.memory(|memory| memory.has_focus(options.id)) {
            return Paste::None;
        }
        let pasted = ui.input(|input| {
            input.events.iter().find_map(|event| match event {
                Event::Paste(text) => Some(text.clone()),
                _ => None,
            })
        });
        let Some(pasted) = pasted.filter(|text| !text.is_empty()) else {
            return Paste::None;
        };
        // En lecture seule, le texte collé remplace tout.
        let replaced = if is_read_only {
            0..self.text.len()
        } else {
            self.selection(ui, options.id)
        };
        let was_replaced = replaced == (0..self.text.len());
        let size = self.text.len() - replaced.len() + pasted.len();
        let is_too_long = size > options.limit;
        if !is_too_long {
            self.was_replaced = was_replaced;
        }
        // Un texte qui devient gros passe en lecture seule sans avoir été mis en page.
        let stays_editable = size <= EDIT_LIMIT || self.is_locked == Some(false);
        if !is_too_long && !is_read_only && stays_editable {
            return Paste::LeftToEditor;
        }
        ui.input_mut(|input| {
            input
                .events
                .retain(|event| !matches!(event, Event::Paste(_)));
        });
        self.too_long = is_too_long;
        if is_too_long {
            return Paste::None;
        }
        self.text.replace_range(replaced, &pasted);
        self.touch();
        Paste::Applied
    }

    /// La sélection, en octets.
    fn selection(&self, ui: &Ui, id: Id) -> Range<usize> {
        let range = TextEdit::load_state(ui.ctx(), id)
            .and_then(|state| state.cursor.char_range())
            .unwrap_or_default()
            .as_sorted_char_range();
        byte_of(&self.text, range.start.0)..byte_of(&self.text, range.end.0)
    }

    /// Rend vrai si le texte a changé.
    fn show_editor(&mut self, ui: &mut Ui, options: &Options<'_>) -> bool {
        ScrollArea::vertical()
            .id_salt("editor")
            .auto_shrink(false)
            .show(ui, |ui| {
                let visible = ui.clip_rect();
                self.prepare_menu(ui, options.id);
                let gutter = self.gutter(ui, options);
                let output = TextEdit::multiline(&mut self.text)
                    .id(options.id)
                    .font(TextStyle::Monospace)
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
                for bubble in bubbles(&self.text, options) {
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

    fn show_rows(&mut self, ui: &mut Ui, options: &Options<'_>) {
        let area = ui.available_rect_before_wrap();
        let response = ui.interact(area, options.id, Sense::click());
        if response.clicked() {
            response.request_focus();
        }
        response.widget_info(|| WidgetInfo::labeled(Role::Document, true, options.title_text));
        response.context_menu(|ui| self.read_only_menu(ui, options));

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

        let bubbles: Vec<_> = bubbles(&self.text, options)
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
            .show_rows(ui, height, starts.len(), |ui, visible| {
                let mut number = 1 + count_breaks(&self.text[..starts[visible.start]]);
                for row in visible {
                    let start = starts[row];
                    let starts_line = start == 0 || self.text[..start].ends_with('\n');
                    let end = starts.get(row + 1).copied().unwrap_or(self.text.len());
                    let line = self.text[start..end].trim_end_matches(['\r', '\n']);
                    let label = Label::new(RichText::new(line).monospace());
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

#[derive(Clone, Copy, PartialEq, Eq)]
enum Paste {
    None,
    /// Le champ d'egui l'insère lui-même : `Ctrl` + `Z` l'annule.
    LeftToEditor,
    Applied,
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

/// La place en octets d'un caractère, ou la fin du texte.
fn byte_of(text: &str, letter: usize) -> usize {
    text.char_indices()
        .nth(letter)
        .map_or(text.len(), |(at, _)| at)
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
