//! Le défilement d'un long bloc de code dans la note, à la molette et avec sa barre (RG-669, RG-670).

use eframe::egui::{Id, Pos2, Rect, Ui, pos2, vec2};

use super::{
    Frame, NoteEditor,
    line_room::CODE_MARGIN,
    mouse::SCROLL_SHARE,
    scroll::{Scroll, Shown},
    scroll_bar::{self, Bar},
};
use crate::tools::notepad::domain::text::note_text::Place;

/// RG-670 : au-delà de cette pause, la molette commence un autre défilement.
const PAUSE: f64 = 0.25;

/// La place des lignes d'un bloc qui défile, à la dernière image.
pub struct BlockPlace {
    /// Une de ses lignes.
    line: usize,
    /// Ce qu'on en voit.
    rect: Rect,
    /// Le haut du bloc, parfois au-dessus de la zone.
    top: f32,
}

#[derive(Clone, Copy)]
enum BlockMove {
    /// Ce qui est caché au-dessus.
    To(f64),
    /// Vers le bas si c'est positif.
    By(f32),
}

/// Un défilement demandé pendant une image, pour la suivante.
#[derive(Clone, Copy)]
pub struct BlockScroll {
    line: usize,
    to: BlockMove,
}

/// Ce que la molette fait défiler, jusqu'à une pause.
#[derive(Clone, Copy)]
pub struct Wheel {
    /// Le bloc qui contient cette ligne. Sinon, la note.
    line: Option<usize>,
    at: f64,
}

impl NoteEditor {
    /// `points` : vers le bas si c'est positif.
    pub(super) fn turn_wheel(&mut self, ui: &Ui, points: f32) {
        if points == 0.0 {
            return;
        }
        let (now, pointer) = ui.input(|input| (input.time, input.pointer.latest_pos()));
        let current = self.wheel.filter(|wheel| now - wheel.at < PAUSE);
        let line = current.map_or_else(|| self.block_under(pointer), |wheel| wheel.line);
        // RG-670 : au bout du bloc, la note prend la suite.
        let line = line.filter(|line| self.layout.can_scroll(*line, points));
        match line {
            Some(line) => self
                .scroll
                .scroll_block(ui, &mut self.layout, line, |layout| {
                    layout.scroll_window(ui, line, points);
                }),
            None => self.scroll.move_by(points),
        }
        self.wheel = Some(Wheel { line, at: now });
    }

    pub(super) fn scroll_waiting_block(&mut self, ui: &Ui) {
        let Some(BlockScroll { line, to }) = self.next_block_scroll.take() else {
            return;
        };
        self.scroll
            .scroll_block(ui, &mut self.layout, line, |layout| match to {
                BlockMove::To(height) => layout.jump_in_window(ui, line, height),
                BlockMove::By(points) => layout.scroll_window(ui, line, points),
            });
    }

    /// RG-674 : une sélection commencée dans un bloc le fait défiler quand la souris en sort. Rend la place
    /// à sélectionner : la note ne l'est pas tant qu'il reste du code.
    pub(super) fn drag_from_block(&mut self, ui: &Ui, anchor: Place, pointer: Pos2) -> Pos2 {
        let Some(block) = self.layout.scrolled_block(anchor.line) else {
            return pointer;
        };
        let mut places = self.block_places.iter();
        let Some(place) = places.find(|place| block.contains(&place.line)) else {
            return pointer;
        };
        let inside = pointer.y.clamp(place.rect.top(), place.rect.bottom() - 1.0);
        let beyond = pointer.y - inside;
        if beyond == 0.0 || !self.layout.can_scroll(block.start, beyond) {
            return pointer;
        }
        self.next_block_scroll = Some(BlockScroll {
            line: block.start,
            to: BlockMove::By(beyond * SCROLL_SHARE),
        });
        ui.ctx().request_repaint();
        pos2(pointer.x, inside)
    }

    fn block_under(&self, pointer: Option<Pos2>) -> Option<usize> {
        let pointer = pointer?;
        let places = self.block_places.iter();
        let mut under = places.filter(|place| place.rect.contains(pointer));
        under.next().map(|place| place.line)
    }

    /// Les barres des blocs affichés. À dessiner après le fond des blocs. La note n'y reçoit pas de clic.
    pub(super) fn show_block_bars(
        &mut self,
        ui: &Ui,
        area: Rect,
        frame: &Frame<'_>,
        shown: &[Shown],
    ) -> Vec<Bar> {
        self.block_places.clear();
        let mut bars = Vec::new();
        for piece in shown {
            let line = piece.piece.line;
            let (Some(block), Some(part)) = (self.layout.scrolled_block(line), piece.part) else {
                continue;
            };
            let y = |y: f32| frame.text.top() + y;
            if let Some(place) = self.block_places.last_mut()
                && block.contains(&place.line)
            {
                place.rect.max.y = y(part.1);
                continue;
            }
            let room = self.layout.room(line);
            let left = frame.text.left() + room.left - room.numbers - CODE_MARGIN * frame.across;
            let right = frame.text.right() - room.right + CODE_MARGIN * frame.across;
            let rect = Rect::from_min_max(pos2(left, y(part.0)), pos2(right, y(part.1)));
            let above = self.layout.shown_above(piece.piece);
            let top = y(part.0 - above);
            self.block_places.push(BlockPlace { line, rect, top });
        }
        for place in &self.block_places {
            let (line, rect) = (place.line, place.rect);
            let Some((hidden, view, total)) = self.layout.window_scroll(line) else {
                continue;
            };
            // Toute la hauteur du bloc, même si la note en cache une partie.
            let bar = Rect::from_min_size(
                pos2(rect.right() - scroll_bar::WIDTH, place.top),
                vec2(scroll_bar::WIDTH, view as f32),
            );
            let Some(start) = self.layout.scrolled_block(line).map(|block| block.start) else {
                continue;
            };
            let id = Id::unique(("code_block_bar", start));
            let Some(bar) = scroll_bar::bar(ui, id, bar, area, (hidden, total)) else {
                continue;
            };
            if let Some(height) = bar.moved_to {
                let to = BlockMove::To(height);
                self.next_block_scroll = Some(BlockScroll { line: start, to });
            }
            bars.push(bar);
        }
        bars
    }

    /// RG-674 : le bloc défile jusqu'au curseur.
    pub(super) fn reveal_in_block(&mut self, ui: &Ui, cursor: Place) {
        let (piece, caret) = self.caret(ui, cursor);
        let caret = caret.translate(-self.layout.text_place(piece));
        self.scroll
            .scroll_block(ui, &mut self.layout, piece.line, |layout| {
                layout.reveal_in_window(ui, piece, caret.top(), caret.bottom());
            });
    }

    /// RG-676 : ce que je tape reste à la même hauteur quand un bloc se réduit au-dessus.
    pub(super) fn keep_cursor_place(&mut self, cursor: Place, before: f64) {
        let (piece, _) = self.layout.piece_at(cursor);
        let top = self.layout.top(piece);
        self.scroll.jump_to(&mut self.layout, top - before);
    }

    pub(super) fn cursor_place(&mut self, cursor: Place) -> f64 {
        let (piece, _) = self.layout.piece_at(cursor);
        self.layout.top(piece) - Scroll::height(self.scroll, &mut self.layout)
    }
}
