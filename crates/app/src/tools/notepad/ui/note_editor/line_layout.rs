//! La mise en page de la note, ligne par ligne. Seules les lignes affichées sont mises en page : la
//! hauteur des autres est estimée. Une ligne très longue est coupée en tranches.

use std::{ops::Range, sync::Arc};

use eframe::egui::{Galley, Ui, text::LayoutJob};

use super::super::formatted_text;
use crate::tools::notepad::domain::{
    history::Splice,
    line::Line,
    note_text::{NoteText, Place},
    style::Style,
};

#[cfg(test)]
#[path = "line_layout_test.rs"]
mod line_layout_test;

/// Au-delà, une ligne est mise en page par tranches.
const LONG_LINE: usize = 10 * 1024;
const SLICE: usize = 2000;
/// Où chercher un espace avant de couper n'importe où.
const SEARCH: usize = 200;
/// Entre deux lignes de la note.
const GAP: f32 = 4.0;
/// Pour estimer la hauteur d'une ligne jamais affichée.
const ROW_HEIGHT: f32 = 20.0;
const LETTER_WIDTH: f32 = 7.5;

/// Une ligne, ou une tranche d'une ligne très longue.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Piece {
    pub line: usize,
    pub slice: usize,
}

struct Slice {
    length: usize,
    height: f32,
}

struct LaidLine {
    line: Arc<Line>,
    height: f32,
    /// Vide pour une ligne ordinaire.
    slices: Vec<Slice>,
}

impl LaidLine {
    fn new(line: &Arc<Line>, width: f32) -> Self {
        let mut laid = Self {
            line: Arc::clone(line),
            height: 0.0,
            slices: Vec::new(),
        };
        if line.text().len() > LONG_LINE {
            laid.slices = cut(line.text(), 0..line.text().len(), width);
        }
        laid.add_heights(width);
        laid
    }

    fn add_heights(&mut self, width: f32) {
        self.height = if self.slices.is_empty() {
            estimate(self.line.text().len(), width) + GAP
        } else {
            self.slices.iter().map(|slice| slice.height).sum::<f32>() + GAP
        };
    }

    /// La ligne a changé. D'une ligne très longue, seules les tranches touchées sont refaites.
    fn update(&mut self, line: &Arc<Line>, width: f32) {
        if self.slices.is_empty() || line.text().len() <= LONG_LINE {
            let height = self.height;
            let was_ordinary = self.slices.is_empty();
            *self = Self::new(line, width);
            if was_ordinary && self.slices.is_empty() {
                // Plus juste que l'estimation, en attendant la mise en page.
                self.height = height;
            }
            return;
        }
        let (start, end) = self.line.common_ends(line);
        let old_length = self.line.text().len();
        let mut kept_start = 0;
        let first = self.slices.iter().take_while(|slice| {
            let fits = kept_start + slice.length <= start;
            kept_start += if fits { slice.length } else { 0 };
            fits
        });
        let first = first.count();
        let mut kept_end = 0;
        let last = self.slices[first..].iter().rev().take_while(|slice| {
            let fits = kept_end + slice.length <= end;
            kept_end += if fits { slice.length } else { 0 };
            fits
        });
        let last = self.slices.len() - last.count();
        debug_assert!(kept_start + kept_end <= old_length);
        let middle = kept_start..line.text().len() - kept_end;
        self.slices
            .splice(first..last, cut(line.text(), middle, width));
        self.line = Arc::clone(line);
        self.add_heights(width);
    }
}

fn estimate(length: usize, width: f32) -> f32 {
    let rows = (length as f32 * LETTER_WIDTH / width.max(1.0)).ceil();
    rows.max(1.0) * ROW_HEIGHT
}

/// Coupe une partie d'un texte en tranches, de préférence après un espace.
fn cut(text: &str, range: Range<usize>, width: f32) -> Vec<Slice> {
    let mut slices = Vec::new();
    let mut start = range.start;
    while start < range.end {
        let mut end = range.end;
        // Une tranche peut doubler pendant la frappe avant d'être recoupée.
        if end - start > 2 * SLICE {
            end = start + SLICE;
            while !text.is_char_boundary(end) {
                end -= 1;
            }
            let mut near = end - SEARCH;
            while !text.is_char_boundary(near) {
                near -= 1;
            }
            let space = text[near..end].rfind([' ', ',']);
            // Ces deux séparateurs font un octet.
            end = space.map_or(end, |space| near + space + 1);
        }
        slices.push(Slice {
            length: end - start,
            height: estimate(end - start, width),
        });
        start = end;
    }
    slices
}

#[derive(Default)]
pub struct LineLayout {
    lines: Vec<LaidLine>,
    /// Où commence chaque ligne, en points depuis le début de la note.
    tops: Vec<f64>,
    is_stale: bool,
    width: f32,
    /// Une autre densité d'écran change légèrement les hauteurs.
    pixels_per_point: f32,
}

impl LineLayout {
    pub fn set_width(&mut self, width: f32, pixels_per_point: f32) {
        if self.width == width && self.pixels_per_point == pixels_per_point {
            return;
        }
        self.width = width;
        self.pixels_per_point = pixels_per_point;
        for laid in &mut self.lines {
            *laid = LaidLine::new(&laid.line, width);
        }
        self.is_stale = true;
    }

    /// Suit les modifications de la note, sans toucher aux autres lignes.
    pub fn follow(&mut self, text: &NoteText, splices: &[Splice]) {
        if self.lines.is_empty() {
            let lines = text.lines().iter();
            self.lines = lines.map(|line| LaidLine::new(line, self.width)).collect();
            self.is_stale = true;
            return;
        }
        let Some(first) = splices.iter().map(|splice| splice.start).min() else {
            return;
        };
        let empty = Arc::default();
        let mut untouched_end = usize::MAX;
        for splice in splices {
            let Splice {
                start,
                removed,
                added,
            } = *splice;
            let common = removed.min(added);
            if removed != added {
                let new = (common..added).map(|_| LaidLine::new(&empty, self.width));
                self.lines.splice(start + common..start + removed, new);
            }
            untouched_end = untouched_end.min(self.lines.len() - start - added);
        }
        // Plusieurs modifications peuvent se suivre : seul l'état final compte.
        for index in first..self.lines.len() - untouched_end {
            let line = text.line(index);
            if !Arc::ptr_eq(&self.lines[index].line, line) {
                self.lines[index].update(line, self.width);
            }
        }
        self.is_stale = true;
    }

    fn range(&self, piece: Piece) -> Range<usize> {
        let laid = &self.lines[piece.line];
        if laid.slices.is_empty() {
            return 0..laid.line.text().len();
        }
        let before = laid.slices[..piece.slice].iter();
        let start: usize = before.map(|slice| slice.length).sum();
        start..start + laid.slices[piece.slice].length
    }

    /// Faux pour un morceau d'avant, que la dernière modification a fait disparaître.
    pub fn contains(&self, piece: Piece) -> bool {
        let laid = self.lines.get(piece.line);
        laid.is_some_and(|laid| piece.slice < laid.slices.len().max(1))
    }

    pub fn last(&self) -> Piece {
        let line = self.lines.len().saturating_sub(1);
        let slices = self.lines.get(line).map_or(0, |laid| laid.slices.len());
        Piece {
            line,
            slice: slices.saturating_sub(1),
        }
    }

    pub fn is_last_of_line(&self, piece: Piece) -> bool {
        piece.slice + 1 >= self.lines[piece.line].slices.len()
    }

    pub fn next(&self, piece: Piece) -> Option<Piece> {
        if !self.is_last_of_line(piece) {
            return Some(Piece {
                slice: piece.slice + 1,
                ..piece
            });
        }
        (piece.line + 1 < self.lines.len()).then_some(Piece {
            line: piece.line + 1,
            slice: 0,
        })
    }

    pub fn previous(&self, piece: Piece) -> Option<Piece> {
        if piece.slice > 0 {
            return Some(Piece {
                slice: piece.slice - 1,
                ..piece
            });
        }
        let line = piece.line.checked_sub(1)?;
        Some(Piece {
            line,
            slice: self.lines[line].slices.len().saturating_sub(1),
        })
    }

    /// Le morceau qui contient cet endroit, et la place dans ce morceau, en octets.
    pub fn piece_at(&self, place: Place) -> (Piece, usize) {
        let mut piece = Piece {
            line: place.line,
            slice: 0,
        };
        let mut at = place.at;
        for slice in &self.lines[place.line].slices {
            // Entre deux tranches, le curseur est au début de la seconde.
            if at < slice.length || self.is_last_of_line(piece) {
                break;
            }
            at -= slice.length;
            piece.slice += 1;
        }
        (piece, at)
    }

    pub fn place(&self, piece: Piece, at: usize) -> Place {
        Place::new(piece.line, self.range(piece).start + at)
    }

    pub fn text(&self, piece: Piece) -> &str {
        &self.lines[piece.line].line.text()[self.range(piece)]
    }

    /// Met un morceau en page. egui garde le résultat tant qu'il est demandé à chaque image : ce qui
    /// n'est plus affiché ne prend donc plus de mémoire.
    pub fn galley(&mut self, ui: &Ui, piece: Piece) -> Arc<Galley> {
        let range = self.range(piece);
        let is_last = self.is_last_of_line(piece);
        let laid = &mut self.lines[piece.line];
        let visuals = ui.visuals();
        let mut job = LayoutJob::default();
        job.wrap.max_width = self.width;
        // Sinon, l'espace que je viens de taper en fin de ligne ne se verrait pas.
        job.keep_trailing_whitespace = true;
        for (part, style) in laid.line.runs_in(range) {
            let format = formatted_text::format(visuals, style);
            job.append(&laid.line.text()[part], 0.0, format);
        }
        if job.is_empty() {
            job.append("", 0.0, formatted_text::format(visuals, Style::default()));
        }
        let galley = ui.fonts_mut(|fonts| fonts.layout_job(job));
        let gap = if is_last { GAP } else { 0.0 };
        let height = galley.size().y;
        let old = match laid.slices.get_mut(piece.slice) {
            Some(slice) => std::mem::replace(&mut slice.height, height),
            None => laid.height - gap,
        };
        if old != height {
            laid.height += height - old;
            self.is_stale = true;
        }
        galley
    }

    /// Avec l'écart qui le sépare du suivant.
    pub fn height(&self, piece: Piece) -> f32 {
        let laid = &self.lines[piece.line];
        match laid.slices.get(piece.slice) {
            Some(slice) if self.is_last_of_line(piece) => slice.height + GAP,
            Some(slice) => slice.height,
            None => laid.height,
        }
    }

    fn refresh(&mut self) {
        if !self.is_stale {
            return;
        }
        self.is_stale = false;
        self.tops.clear();
        let mut top = 0.0;
        for laid in &self.lines {
            self.tops.push(top);
            top += f64::from(laid.height);
        }
        self.tops.push(top);
    }

    /// La hauteur de toute la note, en partie estimée.
    pub fn total(&mut self) -> f64 {
        self.refresh();
        self.tops.last().copied().unwrap_or_default()
    }

    pub fn top(&mut self, piece: Piece) -> f64 {
        self.refresh();
        let before = self.lines[piece.line].slices.iter().take(piece.slice);
        let inside: f32 = before.map(|slice| slice.height).sum();
        self.tops[piece.line] + f64::from(inside)
    }

    /// Le morceau à cette hauteur, et ce qui en dépasse au-dessus.
    pub fn at_height(&mut self, height: f64) -> (Piece, f32) {
        self.refresh();
        let height = height.max(0.0);
        let line = self.tops.partition_point(|top| *top <= height);
        let line = line.saturating_sub(1).min(self.lines.len() - 1);
        let mut rest = (height - self.tops[line]) as f32;
        let mut piece = Piece { line, slice: 0 };
        for slice in &self.lines[line].slices {
            if rest < slice.height || self.is_last_of_line(piece) {
                break;
            }
            rest -= slice.height;
            piece.slice += 1;
        }
        (piece, rest)
    }
}
