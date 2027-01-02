//! La mise en page de la note, ligne par ligne. Seules les lignes affichées sont mises en page : la
//! hauteur des autres est estimée. Une ligne très longue est coupée en tranches.

use std::{
    ops::Range,
    sync::Arc,
    time::{Duration, Instant},
};

use eframe::egui::{Galley, Ui, Vec2, Visuals, text::LayoutJob, vec2};

use super::{
    line_colors::LineColors,
    line_room::{Room, TITLE_BAR_SPACE, rooms},
};
use crate::{
    core::spare_room,
    tools::notepad::{
        domain::{
            default_styles::TitleLooks,
            editing::history::Splice,
            text::{
                block_height::BlockHeight,
                line::Line,
                note_text::{NoteText, Place},
                outline,
            },
        },
        ui::formatted_text,
    },
};
use code_windows::{CodeWindow, LongBlock};

mod code_windows;

#[cfg(test)]
#[path = "line_layout_test.rs"]
mod line_layout_test;

/// Au-delà, une ligne est mise en page par tranches.
const LONG_LINE: usize = 10 * 1024;
const SLICE: usize = 2000;
/// Où chercher un espace avant de couper n'importe où.
const SEARCH: usize = 200;
/// RG-437 : la part d'une image pour lire des couleurs.
const COLORS_TIME: Duration = Duration::from_millis(4);
/// Même au dixième niveau, dans une fenêtre étroite.
const LEAST_WIDTH: f32 = 80.0;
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
    room: Room,
    /// Celle du texte.
    width: f32,
    /// Celle du texte et de l'écart qui suit.
    height: f32,
    /// Vide pour une ligne ordinaire.
    slices: Vec<Slice>,
    /// RG-343 : seulement pour du code. Vide tant que la ligne n'a pas été lue.
    colors: Option<LineColors>,
    /// Dans un bloc qui défile : ce qu'on en voit (RG-669).
    window_height: Option<f32>,
}

impl LaidLine {
    /// Sa place n'est connue qu'ensuite (`refresh_rooms`).
    fn new(line: &Arc<Line>, room: Room, width: f32, zoom: f32) -> Self {
        let mut laid = Self {
            line: Arc::clone(line),
            room,
            width,
            height: 0.0,
            slices: Vec::new(),
            colors: None,
            window_height: None,
        };
        if line.text().len() > LONG_LINE {
            laid.slices = cut(line.text(), 0..line.text().len(), width, zoom);
        }
        laid.add_heights(zoom);
        laid
    }

    fn add_heights(&mut self, zoom: f32) {
        let text = if self.slices.is_empty() {
            estimate(self.line.text().len(), self.width, zoom)
        } else {
            self.slices.iter().map(|slice| slice.height).sum::<f32>()
        };
        self.height = text + GAP * zoom;
    }

    /// La ligne a changé. D'une ligne très longue, seules les tranches touchées sont refaites.
    fn update(&mut self, line: &Arc<Line>, zoom: f32) {
        let (room, width) = (self.room, self.width);
        if self.slices.is_empty() || line.text().len() <= LONG_LINE {
            let height = self.height;
            let was_ordinary = self.slices.is_empty();
            *self = Self::new(line, room, width, zoom);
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
            .splice(first..last, cut(line.text(), middle, width, zoom));
        self.line = Arc::clone(line);
        self.colors = None;
        self.add_heights(zoom);
    }

    /// RG-672 : en rangées de l'écran.
    fn estimated_rows(&self, zoom: f32) -> usize {
        rows(self.line.text().len(), self.width / zoom) as usize
    }

    fn hide_in_window(&mut self) {
        self.room.is_hidden = true;
        self.window_height = None;
    }

    /// Avec ce qui l'entoure. Rien pour une ligne cachée.
    fn whole_height(&self) -> f32 {
        if let Some(height) = self.window_height {
            return height;
        }
        if self.room.is_hidden {
            return 0.0;
        }
        self.room.above + self.height + self.room.below
    }
}

fn estimate(length: usize, width: f32, zoom: f32) -> f32 {
    rows(length, width / zoom) * ROW_HEIGHT * zoom
}

fn rows(length: usize, width: f32) -> f32 {
    (length as f32 * LETTER_WIDTH / width.max(1.0))
        .ceil()
        .max(1.0)
}

/// Coupe une partie d'un texte en tranches, de préférence après un espace.
fn cut(text: &str, range: Range<usize>, width: f32, zoom: f32) -> Vec<Slice> {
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
            height: estimate(end - start, width, zoom),
        });
        start = end;
    }
    slices
}

/// RG-348 : les liens se voient.
fn append_text(
    job: &mut LayoutJob,
    visuals: &Visuals,
    line: &Line,
    range: Range<usize>,
    titles: &TitleLooks,
) {
    let kind = line.kind();
    // RG-691
    let is_bold = titles.of(line).bold;
    for mut part in line.parts_in(range) {
        part.style.bold |= is_bold;
        let format = if part.link.is_some() {
            formatted_text::link_format(visuals, kind, part.style)
        } else {
            formatted_text::line_format(visuals, kind, part.style)
        };
        job.append(&line.text()[part.range], 0.0, format);
    }
}

#[derive(Default)]
pub struct LineLayout {
    lines: Vec<LaidLine>,
    /// Où commence chaque ligne, en points depuis le début de la note.
    tops: Vec<f64>,
    is_stale: bool,
    /// Un type, un niveau ou le nombre de lignes a changé.
    is_moved: bool,
    /// Les lignes dont les couleurs sont à lire.
    uncolored: Option<Range<usize>>,
    /// RG-345 : un bloc de code agrandi, sans cadre ni ligne cachée.
    is_bare: bool,
    /// RG-434 : la hauteur d'un long bloc qui n'a pas la sienne.
    short_block: BlockHeight,
    /// RG-672 : la hauteur d'une rangée de code, écart compris.
    code_row: f32,
    /// RG-669 : les longs blocs de code visibles, dans l'ordre, puis ceux qui défilent.
    long_blocks: Vec<LongBlock>,
    windows: Vec<CodeWindow>,
    width: f32,
    /// Une autre densité d'écran change légèrement les hauteurs.
    pixels_per_point: f32,
    /// RG-685 : 1 à 100 %. Zéro avant la première image.
    zoom: f32,
    titles: TitleLooks,
}

impl LineLayout {
    pub fn bare() -> Self {
        Self {
            is_bare: true,
            ..Self::default()
        }
    }

    pub fn set_width(&mut self, width: f32, pixels_per_point: f32) {
        if self.width == width && self.pixels_per_point == pixels_per_point {
            return;
        }
        self.width = width;
        self.pixels_per_point = pixels_per_point;
        for laid in &mut self.lines {
            laid.width = 0.0;
        }
        self.is_moved = true;
    }

    /// À appeler avant `set_width`.
    pub fn set_looks(&mut self, zoom: f32, titles: TitleLooks) {
        if self.zoom != zoom {
            self.zoom = zoom;
            // Tout est à remettre en page, comme avec une autre largeur.
            self.width = 0.0;
        }
        self.is_moved |= self.titles != titles;
        self.titles = titles;
    }

    pub fn zoom(&self) -> f32 {
        self.zoom
    }

    /// Entre deux lignes.
    fn gap(&self) -> f32 {
        GAP * self.zoom
    }

    pub fn has_bar(&self, line: usize) -> bool {
        self.titles.of(&self.lines[line].line).bar
    }

    pub fn set_code_row(&mut self, height: f32) {
        let height = height + self.gap();
        self.is_moved |= self.code_row != height;
        self.code_row = height;
    }

    /// Redonne sa place à chaque ligne. Seules celles dont la largeur change sont à remettre en page.
    fn refresh_rooms(&mut self, text: &NoteText) {
        let short_block = text.short_block();
        let is_cut_elsewhere = std::mem::replace(&mut self.short_block, short_block) != short_block;
        if !std::mem::take(&mut self.is_moved) && !is_cut_elsewhere {
            return;
        }
        let (rooms, code_blocks) = if self.is_bare {
            (vec![Room::default(); self.lines.len()], Vec::new())
        } else {
            rooms(text.lines())
        };
        for (laid, mut room) in self.lines.iter_mut().zip(rooms) {
            if self.titles.of(&laid.line).bar {
                room.below += TITLE_BAR_SPACE;
            }
            let room = room.zoomed(self.zoom);
            laid.room = room;
            laid.window_height = None;
            let width = (self.width - room.left - room.right).max(LEAST_WIDTH);
            if laid.width != width {
                // Le texte n'a pas changé.
                let colors = laid.colors.take();
                *laid = LaidLine::new(&laid.line, room, width, self.zoom);
                laid.colors = colors;
            }
        }
        self.refresh_windows(text, code_blocks);
        self.is_stale = true;
    }

    /// Suit les modifications de la note, sans toucher aux autres lignes.
    pub fn follow(&mut self, text: &NoteText, splices: &[Splice]) {
        if self.lines.is_empty() {
            let lines = text.lines().iter();
            let lines = lines.map(|line| LaidLine::new(line, Room::default(), 0.0, self.zoom));
            self.lines = lines.collect();
            self.is_moved = true;
            self.forget_colors(0, self.lines.len());
            // Ces lignes sont déjà à jour : une note peut changer avant d'être affichée.
            return self.refresh_rooms(text);
        }
        let Some(first) = splices.iter().map(|splice| splice.start).min() else {
            return self.refresh_rooms(text);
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
            let zoom = self.zoom;
            self.shift_windows(splice);
            if removed != added {
                let new =
                    (common..added).map(|_| LaidLine::new(&empty, Room::default(), 0.0, zoom));
                self.is_moved = true;
                self.lines.splice(start + common..start + removed, new);
            }
            untouched_end = untouched_end.min(self.lines.len() - start - added);
        }
        spare_room::give_back(&mut self.lines);
        // Plusieurs modifications peuvent se suivre : seul l'état final compte.
        let last = self.lines.len() - untouched_end;
        for index in first..last {
            let line = text.line(index);
            let laid = &mut self.lines[index];
            if !Arc::ptr_eq(&laid.line, line) {
                let old = &laid.line;
                self.is_moved |= old.kind() != line.kind() || old.level() != line.level();
                self.is_moved |= self.titles.of(old).bar != self.titles.of(line).bar;
                laid.update(line, self.zoom);
            }
        }
        self.is_stale = true;
        self.forget_colors(first, last);
        let is_moved = self.is_moved;
        self.refresh_rooms(text);
        if !is_moved {
            self.arrange_windows(first..last);
        }
    }

    /// Ces lignes ont changé : leurs couleurs sont à relire.
    fn forget_colors(&mut self, first: usize, last: usize) {
        self.uncolored = Some(match self.uncolored.take() {
            // La fin a pu changer de place. Relire trop de lignes ne coûte qu'une comparaison par ligne.
            Some(waiting) => waiting.start.min(first)..self.lines.len(),
            None => first..last,
        });
    }

    /// RG-343 : lit les lignes de code qui ont changé, puis les suivantes tant que ce qui continue sur
    /// elles a changé aussi. RG-437 : un peu à chaque image. Rend vrai s'il en reste.
    pub fn read_colors(&mut self, text: &NoteText) -> bool {
        let Some(waiting) = self.uncolored.take() else {
            return false;
        };
        let started = Instant::now();
        for index in waiting.start..self.lines.len() {
            let is_code = self.lines[index].line.kind().is_code();
            let continues = is_code && !outline::starts_block(text.lines(), index);
            let above = index.checked_sub(1).filter(|_| continues);
            let above = above.and_then(|above| self.lines[above].colors.as_ref());
            let before = above.map(|above| above.after().clone()).unwrap_or_default();
            let laid = &mut self.lines[index];
            let colors = laid.colors.as_ref();
            let is_right = !is_code || colors.is_some_and(|colors| *colors.before() == before);
            if !is_right {
                laid.colors = Some(LineColors::read(&laid.line, before));
                if started.elapsed() > COLORS_TIME {
                    self.uncolored = Some(index + 1..waiting.end);
                    return true;
                }
            } else if index >= waiting.end {
                return false;
            }
        }
        false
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

    /// Faux pour un morceau d'avant, que la dernière modification a fait disparaître ou a caché.
    pub fn contains(&self, piece: Piece) -> bool {
        if piece.line < self.lines.len()
            && let Some(is_shown) = self.window_contains(piece)
        {
            return is_shown;
        }
        let laid = self.lines.get(piece.line);
        laid.is_some_and(|laid| !laid.room.is_hidden && piece.slice < laid.slices.len().max(1))
    }

    /// Le dernier morceau visible de cette ligne ou d'une ligne plus haut.
    pub fn nearest(&self, line: usize) -> Piece {
        let mut line = line.min(self.lines.len().saturating_sub(1));
        // La première ligne n'est jamais cachée.
        while line > 0 && self.lines[line].room.is_hidden {
            if let Some(piece) = self.nearest_in_window(line) {
                return piece;
            }
            line -= 1;
        }
        if let Some(piece) = self.nearest_in_window(line) {
            return piece;
        }
        let slices = self.lines.get(line).map_or(0, |laid| laid.slices.len());
        Piece {
            line,
            slice: slices.saturating_sub(1),
        }
    }

    /// La place du texte de ce morceau, depuis son coin en haut à gauche.
    pub fn text_place(&self, piece: Piece) -> Vec2 {
        let room = &self.lines[piece.line].room;
        let above = if piece.slice == 0 { room.above } else { 0.0 };
        vec2(room.left, self.text_top_in_window(piece).unwrap_or(above))
    }

    pub fn room(&self, line: usize) -> Room {
        self.lines[line].room
    }

    pub fn is_last_of_line(&self, piece: Piece) -> bool {
        piece.slice + 1 >= self.lines[piece.line].slices.len()
    }

    pub fn next(&self, piece: Piece) -> Option<Piece> {
        match self.next_in_window(piece) {
            Some(Ok(next)) => return Some(next),
            Some(Err(below)) => return self.first_from(below),
            None => {}
        }
        if !self.is_last_of_line(piece) {
            return Some(Piece {
                slice: piece.slice + 1,
                ..piece
            });
        }
        self.first_from(piece.line + 1)
    }

    /// Le premier morceau affiché à partir de cette ligne.
    fn first_from(&self, line: usize) -> Option<Piece> {
        (line..self.lines.len()).find_map(|line| {
            if let Some(piece) = self.first_part(line) {
                return Some(piece);
            }
            let is_hidden = self.lines[line].room.is_hidden;
            (!is_hidden).then_some(Piece { line, slice: 0 })
        })
    }

    pub fn previous(&self, piece: Piece) -> Option<Piece> {
        match self.previous_in_window(piece) {
            Some(Ok(previous)) => return Some(previous),
            Some(Err(start)) => return start.checked_sub(1).map(|line| self.nearest(line)),
            None => {}
        }
        if piece.slice > 0 {
            return Some(Piece {
                slice: piece.slice - 1,
                ..piece
            });
        }
        piece.line.checked_sub(1).map(|line| self.nearest(line))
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
        let gap = if self.is_last_of_line(piece) {
            self.gap()
        } else {
            0.0
        };
        let laid = &mut self.lines[piece.line];
        let visuals = ui.visuals();
        let mut job = LayoutJob::default();
        job.wrap.max_width = laid.width;
        // Sinon, l'espace que je viens de taper en fin de ligne ne se verrait pas.
        job.keep_trailing_whitespace = true;
        if let Some(colors) = &laid.colors {
            colors.append(&mut job, visuals, &laid.line, range);
        } else {
            append_text(&mut job, visuals, &laid.line, range, &self.titles);
        }
        if job.is_empty() {
            let style = laid.line.style_before(0);
            let format = formatted_text::line_format(visuals, laid.line.kind(), style);
            job.append("", 0.0, format);
        }
        for section in &mut job.sections {
            section.format.font_id.size *= self.zoom;
        }
        let galley = ui.fonts_mut(|fonts| fonts.layout_job(job));
        let height = galley.size().y;
        let old = match laid.slices.get_mut(piece.slice) {
            Some(slice) => std::mem::replace(&mut slice.height, height),
            None => laid.height - gap,
        };
        if old != height {
            laid.height += height - old;
            // Dans un bloc qui défile, la note ne change pas de hauteur.
            self.is_stale |= laid.window_height.is_none() && !laid.room.is_hidden;
            self.line_grew(piece.line, height - old);
        }
        galley
    }

    /// Avec ce qui l'entoure, et l'écart qui le sépare du suivant.
    pub fn height(&self, piece: Piece) -> f32 {
        if let Some(height) = self.height_in_window(piece) {
            return height;
        }
        let laid = &self.lines[piece.line];
        let Some(slice) = laid.slices.get(piece.slice) else {
            return laid.whole_height();
        };
        let below = if self.is_last_of_line(piece) {
            self.gap() + laid.room.below
        } else {
            0.0
        };
        self.text_place(piece).y + slice.height + below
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
            top += f64::from(laid.whole_height());
        }
        self.tops.push(top);
        spare_room::give_back(&mut self.tops);
    }

    /// La hauteur de toute la note, en partie estimée.
    pub fn total(&mut self) -> f64 {
        self.refresh();
        self.tops.last().copied().unwrap_or_default()
    }

    pub fn top(&mut self, piece: Piece) -> f64 {
        self.refresh();
        if let Some(above) = self.above_in_line(piece) {
            return self.tops[piece.line] + f64::from(above);
        }
        let before = self.lines[piece.line].slices.iter().take(piece.slice);
        let mut inside: f32 = before.map(|slice| slice.height).sum();
        if piece.slice > 0 {
            inside += self.lines[piece.line].room.above;
        }
        self.tops[piece.line] + f64::from(inside)
    }

    /// Le morceau à cette hauteur, et ce qui en dépasse au-dessus.
    pub fn at_height(&mut self, height: f64) -> (Piece, f32) {
        self.refresh();
        let height = height.max(0.0);
        let line = self.tops.partition_point(|top| *top <= height);
        let line = self.nearest(line.saturating_sub(1)).line;
        let mut rest = (height - self.tops[line]) as f32;
        if let Some(found) = self.part_at_height(line, rest) {
            return found;
        }
        let mut piece = Piece { line, slice: 0 };
        while !self.is_last_of_line(piece) && rest >= self.height(piece) {
            rest -= self.height(piece);
            piece.slice += 1;
        }
        (piece, rest)
    }
}
