//! L'éditeur de la note : un seul texte continu, mis en forme (F-64, RG-323). egui n'en a pas : ses
//! champs mettent tout le texte en page à chaque frappe.
//! La note et ses règles sont dans `domain/editing.rs`. Ici, seulement l'écran, le clavier et la souris.

use std::sync::Arc;

use eframe::egui::{
    EventFilter, Galley, IMEPurpose, Id, Painter, Rect, Sense, Stroke, StrokeKind, TextStyle, Ui,
    WidgetInfo,
    accesskit::Role,
    output::IMEOutput,
    pos2,
    text::{CCursor, CCursorRange, CharIndex},
    text_selection::visuals::{paint_text_cursor, paint_text_selection},
    vec2,
};

use self::{
    line_layout::{LineLayout, Piece},
    scroll::{Scroll, Shown},
};
use crate::{
    tools::notepad::{
        domain::{
            copied_text::CopiedText,
            editing::{Editing, Selection},
            note_text::Place,
        },
        texts::Texts,
    },
    ui::style,
};

mod context_menu;
mod keyboard;
mod line_layout;
mod mouse;
mod scroll;
mod scroll_bar;

/// Entre le bord et le texte.
const PADDING: f32 = 12.0;
/// Le bout de sélection qui montre qu'un retour à la ligne est pris.
const LINE_BREAK_WIDTH: f32 = 6.0;

#[derive(Default)]
pub struct NoteEditor {
    layout: LineLayout,
    scroll: Scroll,
    /// La colonne visée par `↑` et `↓`, même à travers une ligne plus courte.
    wanted_x: Option<f32>,
    /// Le curseur est à la fin d'une ligne de l'écran, et non au début de la suivante : c'est le même
    /// endroit du texte.
    row_end: Option<Place>,
    /// Le curseur doit être ramené à l'écran.
    follows_cursor: bool,
    /// Après un clic dans la barre ou dans un menu, le clavier revient à la note.
    takes_focus: bool,
    /// RG-393 : le texte demandé au presse-papiers arrive juste après cette image.
    plain_paste: Option<u64>,
    /// L'heure de la dernière action, pour le clignotement du curseur.
    acted_at: f64,
    /// Le deuxième clic d'un double-clic ne doit pas déplacer le curseur en tremblant.
    is_selecting: bool,
}

/// Ce qui ne change pas pendant une image.
struct Frame<'a> {
    id: Id,
    /// La place du texte.
    text: Rect,
    texts: &'a Texts,
}

impl NoteEditor {
    /// RG-355 : au même endroit que la dernière fois.
    pub fn at_line(line: usize) -> Self {
        Self {
            scroll: Scroll::at_line(line),
            takes_focus: true,
            ..Self::default()
        }
    }

    pub fn top_line(&self) -> usize {
        self.scroll.line()
    }

    pub fn take_focus(&mut self) {
        self.takes_focus = true;
    }

    pub fn show(
        &mut self,
        ui: &mut Ui,
        area: Rect,
        editing: &mut Editing,
        copied: &mut CopiedText,
        texts: &Texts,
    ) {
        let id = Id::unique("note_editor");
        let inside = area.shrink(1.0);
        let text = Rect::from_min_max(
            inside.min + vec2(PADDING, PADDING / 2.0),
            inside.max - vec2(PADDING.max(scroll_bar::WIDTH), 0.0),
        );
        let field = Rect::from_min_max(
            inside.min,
            pos2(inside.right() - scroll_bar::WIDTH, inside.bottom()),
        );
        let frame = Frame { id, text, texts };
        let view = text.height();
        ui.painter()
            .rect_filled(area, style::CARD_RADIUS, ui.visuals().window_fill);
        let response = ui.interact(field, id, Sense::click_and_drag());

        // Pas pendant le clic lui-même : egui retire le clavier à la note quand on clique ailleurs.
        if self.takes_focus && !ui.input(|input| input.pointer.any_click()) {
            self.takes_focus = false;
            ui.memory_mut(|memory| memory.request_focus(id));
        }
        self.layout
            .set_width(text.width().max(1.0), ui.pixels_per_point());
        self.follow_text(editing);

        if response.contains_pointer() {
            self.scroll
                .move_by(-ui.input(|i| i.smooth_scroll_delta()).y);
        }
        scroll_bar::show(ui, id, inside, &mut self.scroll, &mut self.layout);

        let has_focus = ui.memory(|memory| memory.has_focus(id));
        if has_focus {
            // Les flèches et `Tab` restent dans la note. `Échap` en sort.
            let filter = EventFilter {
                tab: true,
                horizontal_arrows: true,
                vertical_arrows: true,
                escape: false,
            };
            ui.memory_mut(|memory| memory.set_focus_lock_filter(id, filter));
            self.handle_keyboard(ui, &filter, view, editing, copied);
        }
        // Avant de choisir les lignes à afficher : « Couper » peut en faire disparaître.
        response.context_menu(|ui| self.show_menu(ui, editing, copied, texts));
        if std::mem::take(&mut self.follows_cursor) {
            let (piece, caret) = self.caret(ui, editing.selection().cursor);
            self.scroll.reveal(ui, &mut self.layout, piece, caret, view);
        }
        let shown = self.scroll.settle(ui, &mut self.layout, view + PADDING);
        self.handle_mouse(ui, &response, &frame, &shown, editing);

        let has_focus = ui.memory(|memory| memory.has_focus(id));
        self.paint(ui, area, &frame, &shown, editing, has_focus);
        response.widget_info(|| {
            let mut info = WidgetInfo::labeled(Role::MultilineTextInput, true, &texts.note);
            // Ce qui est affiché, et non toute la note : elle peut faire plusieurs Mo.
            let pieces = shown.iter().map(|shown| self.layout.text(shown.piece));
            info.current_text_value = Some(pieces.collect::<Vec<_>>().join("\n"));
            info
        });
    }

    /// À appeler après chaque modification de la note.
    fn follow_text(&mut self, editing: &mut Editing) {
        let splices = editing.take_splices();
        self.layout.follow(editing.text(), &splices);
        self.scroll.stay_inside(&self.layout);
        if !splices.is_empty() {
            self.row_end = None;
            self.wanted_x = None;
        }
    }

    /// Une action vient de déplacer le curseur, ou de changer le texte.
    fn acted(&mut self, ui: &Ui) {
        self.follows_cursor = true;
        self.acted_at = ui.input(|input| input.time);
    }

    /// Le curseur, depuis le haut de son morceau.
    fn caret(&mut self, ui: &Ui, place: Place) -> (Piece, Rect) {
        let (piece, at) = self.layout.piece_at(place);
        let galley = self.layout.galley(ui, piece);
        let letters = self.layout.text(piece)[..at].chars().count();
        let cursor = self.cursor(place, letters);
        (piece, galley.pos_from_cursor(cursor))
    }

    fn cursor(&self, place: Place, letters: usize) -> CCursor {
        CCursor {
            index: CharIndex(letters),
            prefer_next_row: self.row_end != Some(place),
        }
    }

    /// L'endroit du texte à cette place du morceau.
    fn place_in(&mut self, piece: Piece, galley: &Galley, x: f32, y: f32) -> Place {
        let cursor = galley.cursor_from_pos(vec2(x, y));
        self.place_of(piece, cursor)
    }

    fn place_of(&mut self, piece: Piece, cursor: CCursor) -> Place {
        let text = self.layout.text(piece);
        let at = text.char_indices().nth(cursor.index.0);
        let at = at.map_or(text.len(), |(at, _)| at);
        let place = self.layout.place(piece, at);
        self.row_end = (!cursor.prefer_next_row).then_some(place);
        place
    }

    fn paint(
        &self,
        ui: &Ui,
        area: Rect,
        frame: &Frame<'_>,
        shown: &[Shown],
        editing: &Editing,
        has_focus: bool,
    ) {
        let visuals = ui.visuals();
        let edge = if has_focus {
            visuals.selection.bg_fill
        } else {
            visuals.widgets.noninteractive.bg_stroke.color
        };
        let edge = Stroke::new(1.0, edge);
        ui.painter()
            .rect_stroke(area, style::CARD_RADIUS, edge, StrokeKind::Inside);
        let painter = ui.painter().with_clip_rect(Rect::from_min_max(
            pos2(area.left() + 1.0, area.top() + 1.0),
            pos2(area.right() - scroll_bar::WIDTH, area.bottom() - 1.0),
        ));
        let selection = editing.selection();
        for piece in shown {
            let origin = frame.text.min + vec2(0.0, piece.top);
            let mut galley = Arc::clone(&piece.galley);
            if let Some((start, end, takes_break)) = self.selected_part(piece.piece, selection) {
                let range = CCursorRange::two(CCursor::new(start), CCursor::new(end));
                paint_text_selection(&mut galley, visuals, &range, None);
                if takes_break {
                    let place = galley.pos_from_cursor(galley.end());
                    let place = place.translate(origin.to_vec2());
                    let place =
                        Rect::from_min_size(place.min, vec2(LINE_BREAK_WIDTH, place.height()));
                    painter.rect_filled(place, 0.0, visuals.selection.bg_fill);
                }
            }
            painter.galley(origin, galley, visuals.text_color());
        }
        if editing.text().is_empty() {
            let font = TextStyle::Body.resolve(ui.style());
            let hint = frame.texts.empty_note.clone();
            let color = visuals.weak_text_color();
            let hint = painter.layout(hint, font, color, frame.text.width());
            painter.galley(frame.text.min, hint, color);
        }
        if has_focus && ui.input(|input| input.focused) {
            self.paint_cursor(ui, &painter, frame, shown, selection.cursor);
        }
    }

    fn paint_cursor(
        &self,
        ui: &Ui,
        painter: &Painter,
        frame: &Frame<'_>,
        shown: &[Shown],
        place: Place,
    ) {
        let (piece, at) = self.layout.piece_at(place);
        let Some(shown) = shown.iter().find(|shown| shown.piece == piece) else {
            return;
        };
        let letters = self.layout.text(piece)[..at].chars().count();
        let caret = shown
            .galley
            .pos_from_cursor(self.cursor(place, letters))
            .translate(frame.text.min.to_vec2() + vec2(0.0, shown.top));
        let elapsed = ui.input(|input| input.time) - self.acted_at;
        paint_text_cursor(ui, painter, caret, elapsed);
        // Sans cela, Windows n'envoie ni les emojis de son panneau, ni les autres saisies composées.
        ui.output_mut(|output| {
            output.ime = Some(IMEOutput {
                purpose: IMEPurpose::Normal,
                rect: frame.text,
                cursor_rect: caret,
                should_interrupt_composition: false,
            });
        });
    }

    /// La part sélectionnée d'un morceau, en caractères, et si le retour à la ligne en fait partie.
    fn selected_part(&self, piece: Piece, selection: Selection) -> Option<(usize, usize, bool)> {
        let (start, end) = (selection.start(), selection.end());
        let text = self.layout.text(piece);
        let first = self.layout.place(piece, 0);
        let last = self.layout.place(piece, text.len());
        let takes_break =
            self.layout.is_last_of_line(piece) && start <= last && end.line > piece.line;
        if selection.is_empty() || end < first || last < start {
            return None;
        }
        let letters = |place: Place| {
            let at = place.clamp(first, last).at - first.at;
            text[..at].chars().count()
        };
        Some((letters(start), letters(end), takes_break))
    }
}
