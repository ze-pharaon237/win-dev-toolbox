//! Un long bloc de code défile sur place (F-91, RG-669) : seule une partie de ses lignes est affichée,
//! dans une fenêtre dont la hauteur ne change pas (RG-672). Ses autres lignes sont cachées.

use std::ops::Range;

use eframe::egui::Ui;

use super::{LineLayout, Piece};
use crate::tools::notepad::{
    domain::{
        editing::history::Splice,
        text::{note_text::NoteText, visible_lines},
    },
    ui::note_editor::line_room::CODE_FOOTER,
};

/// Entre le curseur et le bord de la fenêtre.
const MARGIN: f32 = 2.0;

/// Un morceau affiché dans une fenêtre, parfois en partie.
#[derive(Clone, Copy, Debug)]
struct Part {
    piece: Piece,
    /// Ce qui en dépasse au-dessus de la fenêtre.
    cut: f32,
    /// Ce qu'on en voit.
    height: f32,
}

pub(super) struct CodeWindow {
    block: Range<usize>,
    /// La plus grande hauteur de ses lignes affichées, sans l'en-tête ni la dernière rangée.
    height: f32,
    /// L'en-tête, et la dernière rangée.
    above: f32,
    below: f32,
    /// Où en est le défilement : un morceau, et ce qui en dépasse au-dessus.
    top: Piece,
    hidden: f32,
    /// La hauteur des lignes au-dessus de celle de `top`, et celle de tout le bloc. Tenues à jour : un bloc
    /// peut avoir un million de lignes.
    before: f64,
    total: f64,
    /// Jamais vide.
    parts: Vec<Part>,
    /// L'image où ses lignes ont été mises en page.
    settled: Option<u64>,
}

impl CodeWindow {
    fn first(&self) -> Piece {
        self.parts.first().map_or(self.top, |part| part.piece)
    }

    fn last(&self) -> Piece {
        self.parts.last().map_or(self.top, |part| part.piece)
    }

    fn at(&self, piece: Piece) -> Option<usize> {
        self.parts.iter().position(|part| part.piece == piece)
    }

    fn height_of(&self, at: usize) -> f32 {
        let above = if at == 0 { self.above } else { 0.0 };
        let is_last = at + 1 == self.parts.len();
        above + self.parts[at].height + if is_last { self.below } else { 0.0 }
    }
}

/// Un long bloc de code.
#[derive(Clone, Debug)]
pub struct LongBlock {
    pub lines: Range<usize>,
    /// Affiché en entier, sans défiler (RG-671).
    pub is_whole: bool,
}

impl LineLayout {
    fn window_at(&self, line: usize) -> Option<usize> {
        let after = self
            .windows
            .partition_point(|window| window.block.start <= line);
        let at = after.checked_sub(1)?;
        self.windows[at].block.contains(&line).then_some(at)
    }

    pub(super) fn window_of(&self, line: usize) -> Option<&CodeWindow> {
        self.window_at(line).map(|at| &self.windows[at])
    }

    /// Le bloc qui défile, à cette ligne.
    pub fn scrolled_block(&self, line: usize) -> Option<Range<usize>> {
        self.window_of(line).map(|window| window.block.clone())
    }

    pub fn long_block(&self, line: usize) -> Option<&LongBlock> {
        let after = self
            .long_blocks
            .partition_point(|block| block.lines.start <= line);
        let block = &self.long_blocks[after.checked_sub(1)?];
        block.lines.contains(&line).then_some(block)
    }

    pub fn has_whole_block(&self) -> bool {
        self.long_blocks.iter().any(|block| block.is_whole)
    }

    /// La première ligne affichée d'un bloc qui défile n'est pas toujours celle du bloc.
    pub fn is_first_part(&self, piece: Piece) -> bool {
        self.window_of(piece.line)
            .is_some_and(|window| window.first() == piece)
    }

    pub fn is_last_part(&self, piece: Piece) -> bool {
        self.window_of(piece.line)
            .is_some_and(|window| window.last() == piece)
    }

    /// Ce qu'on voit d'un morceau, depuis son haut : au-delà, il sort de la fenêtre de son bloc.
    pub fn visible_part(&self, piece: Piece) -> Option<(f32, f32)> {
        let window = self.window_of(piece.line)?;
        let at = window.at(piece)?;
        let top = if at == 0 { window.above } else { 0.0 };
        Some((top, top + window.parts[at].height))
    }

    // --- Les mêmes questions que pour une ligne ordinaire. `None` : elle est hors d'un bloc qui défile. ---

    pub(super) fn window_contains(&self, piece: Piece) -> Option<bool> {
        let window = self.window_of(piece.line)?;
        Some(window.at(piece).is_some())
    }

    pub(super) fn nearest_in_window(&self, line: usize) -> Option<Piece> {
        let window = self.window_of(line)?;
        let shown = window.parts.iter().rev();
        let above = shown.map(|part| part.piece).find(|it| it.line <= line);
        Some(above.unwrap_or(window.first()))
    }

    /// `Err` : la première ligne sous le bloc.
    pub(super) fn next_in_window(&self, piece: Piece) -> Option<Result<Piece, usize>> {
        let window = self.window_of(piece.line)?;
        let next = window.at(piece).and_then(|at| window.parts.get(at + 1));
        Some(next.map(|part| part.piece).ok_or(window.block.end))
    }

    /// `Err` : la première ligne du bloc.
    pub(super) fn previous_in_window(&self, piece: Piece) -> Option<Result<Piece, usize>> {
        let window = self.window_of(piece.line)?;
        let previous = window.at(piece).and_then(|at| at.checked_sub(1));
        let previous = previous.map(|at| window.parts[at].piece);
        Some(previous.ok_or(window.block.start))
    }

    /// Le haut du texte, au-dessus de ce qui est affiché s'il dépasse.
    pub(super) fn text_top_in_window(&self, piece: Piece) -> Option<f32> {
        let window = self.window_of(piece.line)?;
        let Some(at) = window.at(piece) else {
            return Some(0.0);
        };
        let above = if at == 0 { window.above } else { 0.0 };
        Some(above - window.parts[at].cut)
    }

    pub(super) fn height_in_window(&self, piece: Piece) -> Option<f32> {
        let window = self.window_of(piece.line)?;
        Some(window.at(piece).map_or(0.0, |at| window.height_of(at)))
    }

    /// Ce qui est affiché au-dessus de ce morceau, dans sa ligne.
    pub(super) fn above_in_line(&self, piece: Piece) -> Option<f32> {
        let window = self.window_of(piece.line)?;
        let parts = window.parts.iter().enumerate();
        let before = parts.filter(|(_, part)| part.piece.line == piece.line && part.piece < piece);
        Some(before.map(|(at, _)| window.height_of(at)).sum())
    }

    /// Le morceau affiché à cette hauteur de sa ligne, et ce qui en dépasse au-dessus.
    pub(super) fn part_at_height(&self, line: usize, mut rest: f32) -> Option<(Piece, f32)> {
        let window = self.window_of(line)?;
        let parts = window.parts.iter().enumerate();
        let mut found = (window.first(), 0.0);
        for (at, part) in parts.filter(|(_, part)| part.piece.line == line) {
            found = (part.piece, rest);
            let height = window.height_of(at);
            if rest < height {
                break;
            }
            rest -= height;
        }
        Some(found)
    }

    // --- Le défilement ---

    /// À rappeler quand les lignes ont leur largeur. `blocks` : les blocs de code visibles.
    pub(super) fn refresh_windows(&mut self, text: &NoteText, blocks: Vec<Range<usize>>) {
        let old = std::mem::take(&mut self.windows);
        self.long_blocks.clear();
        for block in blocks {
            let height = visible_lines::block_height(text.lines(), block.start, text.short_block());
            let rows = height.lines();
            let lines = &self.lines[block.clone()];
            // Le nombre de rangées est estimé, et ne dépend pas de ce qui a déjà été affiché.
            let mut room_left = rows;
            let is_long = lines.iter().any(|laid| {
                let needed = laid.estimated_rows(self.zoom);
                let is_over = needed > room_left;
                room_left = room_left.saturating_sub(needed);
                is_over
            });
            if !is_long {
                continue;
            }
            let is_whole = visible_lines::is_expanded(text.lines(), block.start);
            self.long_blocks.push(LongBlock {
                lines: block.clone(),
                is_whole,
            });
            let last = block.end - 1;
            self.lines[last].room.below += CODE_FOOTER * self.zoom;
            if is_whole {
                continue;
            }
            let (above, below) = (
                self.lines[block.start].room.above,
                self.lines[last].room.below,
            );
            for laid in &mut self.lines[block.clone()] {
                laid.room.is_hidden = true;
                (laid.room.above, laid.room.below) = (0.0, 0.0);
            }
            let known = old.binary_search_by_key(&block.start, |window| window.block.start);
            let known = known.ok().map(|at| (old[at].top, old[at].hidden));
            let start = Piece {
                line: block.start,
                slice: 0,
            };
            let (top, hidden) = known.unwrap_or((start, 0.0));
            self.windows.push(CodeWindow {
                height: rows as f32 * self.code_row,
                above,
                below,
                top,
                hidden,
                before: 0.0,
                total: 0.0,
                parts: Vec::new(),
                settled: None,
                block,
            });
            let at = self.windows.len() - 1;
            self.measure_window(at);
            self.arrange(None, at);
        }
    }

    /// Un bloc plus bas change de place, et ce qui est affiché reste affiché.
    pub(super) fn shift_windows(&mut self, splice: &Splice) {
        let end = splice.start + splice.removed;
        for window in &mut self.windows {
            let moved = |line: usize| line + splice.added - splice.removed;
            if end <= window.block.start {
                window.block = moved(window.block.start)..moved(window.block.end);
                window.top.line = moved(window.top.line);
            } else if end <= window.top.line {
                window.top.line = moved(window.top.line);
            }
        }
    }

    /// Ces lignes viennent de changer : un morceau affiché a pu disparaître.
    pub(super) fn arrange_windows(&mut self, changed: Range<usize>) {
        for at in 0..self.windows.len() {
            let block = &self.windows[at].block;
            if block.start < changed.end && changed.start < block.end {
                self.measure_window(at);
                self.arrange(None, at);
            }
        }
    }

    fn heights(&self, lines: Range<usize>) -> f64 {
        let lines = self.lines[lines].iter();
        lines.map(|laid| f64::from(laid.height)).sum()
    }

    fn measure_window(&mut self, at: usize) {
        let window = &self.windows[at];
        let block = window.block.clone();
        let top = window.top.line.clamp(block.start, block.end - 1);
        let (before, total) = (self.heights(block.start..top), self.heights(block.clone()));
        let window = &mut self.windows[at];
        window.top.line = top;
        (window.before, window.total) = (before, total);
    }

    /// La hauteur d'une ligne vient de se préciser.
    pub(super) fn line_grew(&mut self, line: usize, points: f32) {
        if let Some(at) = self.window_at(line) {
            let window = &mut self.windows[at];
            window.total += f64::from(points);
            if line < window.top.line {
                window.before += f64::from(points);
            }
        }
    }

    fn last_slice(&self, line: usize) -> usize {
        self.lines[line].slices.len().saturating_sub(1)
    }

    fn piece_below(&self, piece: Piece, block: &Range<usize>) -> Option<Piece> {
        if !self.is_last_of_line(piece) {
            let slice = piece.slice + 1;
            return Some(Piece { slice, ..piece });
        }
        let line = piece.line + 1;
        block.contains(&line).then_some(Piece { line, slice: 0 })
    }

    fn piece_above(&self, piece: Piece, block: &Range<usize>) -> Option<Piece> {
        if piece.slice > 0 {
            let slice = piece.slice - 1;
            return Some(Piece { slice, ..piece });
        }
        let line = piece.line.checked_sub(1)?;
        let slice = block.contains(&line).then(|| self.last_slice(line))?;
        Some(Piece { line, slice })
    }

    /// La dernière hauteur connue d'un morceau entier.
    fn known_height(&self, piece: Piece) -> f32 {
        let laid = &self.lines[piece.line];
        let Some(slice) = laid.slices.get(piece.slice) else {
            return laid.height;
        };
        let is_last = self.is_last_of_line(piece);
        slice.height + if is_last { self.gap() } else { 0.0 }
    }

    /// Mis en page si `ui` est donné.
    fn whole_piece(&mut self, ui: Option<&Ui>, piece: Piece) -> f32 {
        if let Some(ui) = ui {
            self.galley(ui, piece);
        }
        self.known_height(piece)
    }

    /// Choisit les lignes affichées, sans dépasser ni le début ni la fin du bloc.
    fn arrange(&mut self, ui: Option<&Ui>, at: usize) {
        let window = &self.windows[at];
        let (block, height) = (window.block.clone(), window.height);
        let (mut top, mut hidden) = (window.top, window.hidden);
        let start = Piece {
            line: block.start,
            slice: 0,
        };
        top.line = top.line.clamp(block.start, block.end - 1);
        top.slice = top.slice.min(self.last_slice(top.line));
        let mut parts = Vec::new();
        loop {
            while hidden < 0.0 {
                let Some(above) = self.piece_above(top, &block) else {
                    hidden = 0.0;
                    break;
                };
                top = above;
                hidden += self.whole_piece(ui, above);
            }
            loop {
                let whole = self.whole_piece(ui, top);
                if hidden < whole {
                    break;
                }
                let Some(below) = self.piece_below(top, &block) else {
                    break;
                };
                hidden -= whole;
                top = below;
            }
            parts.clear();
            let mut y = -hidden;
            let mut next = Some(top);
            while let Some(piece) = next.filter(|_| y < height) {
                let bottom = y + self.whole_piece(ui, piece);
                let cut = (-y).max(0.0);
                parts.push(Part {
                    piece,
                    cut,
                    height: (bottom.min(height) - y - cut).max(0.0),
                });
                y = bottom;
                next = self.piece_below(piece, &block);
            }
            let empty = height - y;
            let is_at_start = top == start && hidden <= 0.0;
            if next.is_some() || empty < 0.5 || is_at_start {
                break;
            }
            hidden -= empty;
        }
        let old = self.windows[at].top.line;
        let passed = if old <= top.line {
            self.heights(old..top.line)
        } else {
            -self.heights(top.line..old)
        };
        self.show_parts(at, parts);
        let window = &mut self.windows[at];
        window.before += passed;
        (window.top, window.hidden) = (top, hidden);
    }

    fn show_parts(&mut self, at: usize, parts: Vec<Part>) {
        let whole = |window: &CodeWindow| -> f32 {
            (0..window.parts.len()).map(|at| window.height_of(at)).sum()
        };
        let old_height = whole(&self.windows[at]);
        let old = std::mem::replace(&mut self.windows[at].parts, parts);
        for part in &old {
            if let Some(laid) = self.lines.get_mut(part.piece.line) {
                laid.hide_in_window();
            }
        }
        let window = &self.windows[at];
        for (index, part) in window.parts.iter().enumerate() {
            let laid = &mut self.lines[part.piece.line];
            laid.room.is_hidden = false;
            *laid.window_height.get_or_insert_default() += window.height_of(index);
        }
        if self.is_stale || old.is_empty() || (whole(window) - old_height).abs() > 0.01 {
            self.is_stale = true;
            return;
        }
        // Le bloc garde sa hauteur : seules les lignes qui viennent de défiler changent de place.
        let first = old[0].piece.line.min(window.first().line);
        let last = old[old.len() - 1].piece.line.max(window.last().line);
        for line in first..last {
            self.tops[line + 1] = self.tops[line] + f64::from(self.lines[line].whole_height());
        }
    }

    /// Met en page ce qui est affiché du bloc de cette ligne, une fois par image.
    pub fn settle_window(&mut self, ui: &Ui, line: usize) {
        let Some(at) = self.window_at(line) else {
            return;
        };
        let now = Some(ui.ctx().cumulative_frame_nr());
        if self.windows[at].settled != now {
            self.arrange(Some(ui), at);
            self.windows[at].settled = now;
        }
    }

    /// Le défilement de la note arrive sur ce morceau, d'en haut ou d'en bas.
    pub fn entered(&mut self, ui: &Ui, piece: Piece, from_above: bool) -> Piece {
        let Some(at) = self.window_at(piece.line) else {
            return piece;
        };
        if self.windows[at].settled == Some(ui.ctx().cumulative_frame_nr()) {
            return piece;
        }
        self.settle_window(ui, piece.line);
        let window = &self.windows[at];
        if from_above {
            window.first()
        } else {
            window.last()
        }
    }

    /// La place d'un morceau affiché dans la fenêtre de son bloc, en-tête compris.
    pub fn offset_in_window(&self, piece: Piece) -> Option<f32> {
        let window = self.window_of(piece.line)?;
        let before = 0..window.at(piece)?;
        Some(before.map(|at| window.height_of(at)).sum())
    }

    /// Ce qui est affiché du bloc au-dessus de ce morceau, sans l'en-tête.
    pub fn shown_above(&self, piece: Piece) -> f32 {
        let window = self.window_of(piece.line);
        let before = window.and_then(|window| Some(&window.parts[..window.at(piece)?]));
        before.map_or(0.0, |parts| parts.iter().map(|part| part.height).sum())
    }

    pub fn first_part(&self, line: usize) -> Option<Piece> {
        self.window_of(line).map(CodeWindow::first)
    }

    /// Faux au début du bloc, ou à sa fin pour un nombre positif.
    pub fn can_scroll(&self, line: usize, points: f32) -> bool {
        let Some(window) = self.window_of(line) else {
            return false;
        };
        if points < 0.0 {
            let start = Piece {
                line: window.block.start,
                slice: 0,
            };
            return window.top != start || window.hidden > 0.5;
        }
        let Some(last) = window.parts.last() else {
            return false;
        };
        let end = last.cut + last.height;
        let whole = self.known_height(last.piece);
        self.piece_below(last.piece, &window.block).is_some() || end + 0.5 < whole
    }

    pub fn scroll_window(&mut self, ui: &Ui, line: usize, points: f32) {
        if let Some(at) = self.window_at(line) {
            self.windows[at].hidden += points;
            self.windows[at].settled = None;
            self.settle_window(ui, line);
        }
    }

    /// Ce qui est caché au-dessus, ce qui est affiché, et la hauteur de tout le bloc, en partie estimée.
    pub fn window_scroll(&self, line: usize) -> Option<(f64, f64, f64)> {
        let window = self.window_of(line)?;
        let slices = self.lines[window.top.line].slices.iter();
        let inside: f32 = slices.take(window.top.slice).map(|it| it.height).sum();
        let hidden = window.before + f64::from(inside + window.hidden);
        Some((hidden, f64::from(window.height), window.total))
    }

    /// `height` : ce qui doit être caché au-dessus.
    pub fn jump_in_window(&mut self, ui: &Ui, line: usize, height: f64) {
        let Some(at) = self.window_at(line) else {
            return;
        };
        let window = &self.windows[at];
        let (block, mut top, mut before) = (window.block.clone(), window.top.line, window.before);
        while top > block.start && before > height {
            top -= 1;
            before -= f64::from(self.lines[top].height);
        }
        while top + 1 < block.end && before + f64::from(self.lines[top].height) <= height {
            before += f64::from(self.lines[top].height);
            top += 1;
        }
        let window = &mut self.windows[at];
        window.top = Piece {
            line: top,
            slice: 0,
        };
        window.before = before;
        window.hidden = (height - before) as f32;
        window.settled = None;
        self.settle_window(ui, line);
    }

    /// RG-674 : défile juste assez pour montrer cette partie d'un morceau, depuis le haut de son texte.
    pub fn reveal_in_window(&mut self, ui: &Ui, piece: Piece, top: f32, bottom: f32) {
        let Some(at) = self.window_at(piece.line) else {
            return;
        };
        self.settle_window(ui, piece.line);
        let window = &self.windows[at];
        let part = window.at(piece).map(|at| window.parts[at]);
        if part.is_some_and(|part| top + 0.5 >= part.cut && bottom <= part.cut + part.height + 0.5)
        {
            return;
        }
        let is_above = part.map_or(piece < window.top, |part| top < part.cut);
        let height = window.height;
        let before = self.heights(window.block.start..piece.line);
        let window = &mut self.windows[at];
        window.before = before;
        window.top = piece;
        window.hidden = if is_above {
            (top - MARGIN).max(0.0)
        } else {
            bottom + MARGIN - height
        };
        window.settled = None;
        self.settle_window(ui, piece.line);
    }

    // --- Le curseur : il va partout, même où le bloc n'a pas encore défilé (RG-674) ---

    /// Le morceau sous celui-ci dans la note.
    pub fn below_cursor(&self, piece: Piece) -> Option<Piece> {
        let next = match self.window_of(piece.line) {
            Some(window) => {
                let below = self.piece_below(piece, &window.block);
                if below.is_some() {
                    return below;
                }
                self.first_from(window.block.end)?
            }
            None => self.next(piece)?,
        };
        // D'en haut, un bloc commence à sa première ligne.
        Some(self.window_of(next.line).map_or(next, |window| Piece {
            line: window.block.start,
            slice: 0,
        }))
    }

    /// Le morceau au-dessus de celui-ci dans la note.
    pub fn above_cursor(&self, piece: Piece) -> Option<Piece> {
        if let Some(window) = self.window_of(piece.line)
            && let Some(above) = self.piece_above(piece, &window.block)
        {
            return Some(above);
        }
        if piece.slice > 0 {
            return self.previous(piece);
        }
        let line = piece.line.checked_sub(1)?;
        let line = match self.window_of(line) {
            Some(window) => window.block.end - 1,
            None => self.nearest(line).line,
        };
        // Un accordéon replié n'a pas de bloc visible : cette ligne l'est donc.
        let slice = self.last_slice(line);
        Some(Piece { line, slice })
    }
}
