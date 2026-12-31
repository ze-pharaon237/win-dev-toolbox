//! Où commence chaque rangée affichée d'un texte (RG-630). Une rangée est une ligne, ou une partie d'une
//! ligne trop longue pour le champ (RG-631). Elles ont toutes la même hauteur : il suffit de leur numéro pour
//! savoir lesquelles se voient, sans mettre le reste en page.

use std::{collections::HashMap, ops::Range};

use eframe::egui::{Context, FontId, TextStyle, Ui};

use crate::core::spare_room;

#[cfg(test)]
#[path = "rows_test.rs"]
mod rows_test;

/// RG-86 : le même point que celui des champs d'egui.
pub const MASK: &str = "•";
/// Un arrondi ne fait pas passer une lettre à la rangée suivante.
const ROUNDING: f32 = 0.01;

/// La largeur des lettres. La police est à chasse fixe, mais un emoji ou un idéogramme peut venir d'une
/// autre.
pub struct Widths {
    /// Vide dans les tests, qui n'ont pas de police.
    ctx: Option<Context>,
    pub font: FontId,
    pub letter: f32,
    pub is_masked: bool,
    known: HashMap<char, f32>,
}

impl Widths {
    pub fn new(ui: &Ui, is_masked: bool) -> Self {
        let font = TextStyle::Monospace.resolve(ui.style());
        let letter = if is_masked { MASK } else { "0" };
        let letter = letter.chars().next().unwrap_or('0');
        let letter = ui.fonts_mut(|fonts| fonts.glyph_width(&font, letter));
        Self {
            ctx: Some(ui.ctx().clone()),
            font,
            letter: letter.max(1.0),
            is_masked,
            known: HashMap::new(),
        }
    }

    fn of(&mut self, letter: char) -> f32 {
        if self.is_masked || letter == ' ' || letter.is_ascii_graphic() {
            return self.letter;
        }
        let (ctx, font, usual) = (&self.ctx, &self.font, self.letter);
        *self.known.entry(letter).or_insert_with(|| {
            ctx.as_ref().map_or(usual, |ctx| {
                ctx.fonts_mut(|fonts| fonts.glyph_width(font, letter))
            })
        })
    }

    /// Une ligne sans rien de particulier : inutile d'y regarder chaque lettre.
    fn is_plain(&self, line: &str) -> bool {
        line.bytes().all(|byte| (b' '..=b'~').contains(&byte))
    }

    pub fn sum(&mut self, line: &str) -> f32 {
        if self.is_plain(line) {
            return line.len() as f32 * self.letter;
        }
        line.chars().map(|letter| self.of(letter)).sum()
    }

    /// RG-631 : la partie de `line` entre ces deux places, avec une ou deux lettres de plus de chaque côté.
    /// Rend aussi la largeur de ce qui la précède.
    pub fn part(&mut self, line: &str, [first, last]: [f32; 2]) -> (Range<usize>, f32) {
        if self.is_plain(line) {
            let start = ((first / self.letter) as usize).saturating_sub(1);
            let start = start.min(line.len());
            let end = (last / self.letter) as usize + 2;
            return (start..end.min(line.len()), start as f32 * self.letter);
        }
        let mut x = 0.0;
        // Les deux dernières lettres vues, et la place où chacune commence.
        let mut start = (0, 0.0);
        let mut previous = (0, 0.0);
        let mut left_after = None;
        for (at, letter) in line.char_indices() {
            match left_after {
                Some(0) => return (start.0..at, start.1),
                Some(count) => left_after = Some(count - 1),
                None => {}
            }
            if x <= first {
                start = previous;
            }
            previous = (at, x);
            x += self.of(letter);
            if left_after.is_none() && x > last {
                left_after = Some(1);
            }
        }
        if x <= first {
            start = (line.len(), x);
        }
        (start.0..line.len(), start.1)
    }
}

/// Comment couper une ligne trop longue.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wrap {
    /// Infinie : une ligne n'est jamais coupée (RG-509).
    pub width: f32,
    /// fix-0003 : à n'importe quel caractère, et non après un espace.
    pub cuts_anywhere: bool,
}

/// Une partie du texte vient d'être remplacée, en octets.
#[derive(Clone, Copy, Debug)]
pub struct Changed {
    pub start: usize,
    pub removed: usize,
    pub added: usize,
}

pub struct Rows {
    wrap: Wrap,
    letter: f32,
    /// En octets. Il y en a toujours une.
    starts: Vec<usize>,
    /// La largeur de la plus longue, si elles ne sont pas coupées.
    pub longest: f32,
    waiting: Option<Changed>,
}

impl Rows {
    pub fn new(text: &str, wrap: Wrap, widths: &mut Widths) -> Self {
        let mut rows = Self {
            wrap,
            letter: widths.letter,
            starts: vec![0],
            longest: 0.0,
            waiting: None,
        };
        let mut start = 0;
        while let Some(next) = rows.next_start(text, start, widths) {
            rows.starts.push(next);
            start = next;
        }
        rows.measure(text, widths);
        rows
    }

    pub fn fits(&self, wrap: Wrap, widths: &Widths) -> bool {
        self.wrap == wrap && self.letter == widths.letter
    }

    fn measure(&mut self, text: &str, widths: &mut Widths) {
        if self.wrap.width.is_infinite() {
            let lines = text.split('\n').map(|line| widths.sum(line));
            self.longest = lines.fold(0.0, f32::max);
        }
    }

    /// À suivre par `refresh`. Rend faux s'il faut tout recommencer.
    pub fn wait_for(&mut self, changed: Changed) -> bool {
        self.waiting.replace(changed).is_none()
    }

    /// RG-630 : refait seulement les rangées touchées par la dernière modification.
    pub fn refresh(&mut self, text: &str, widths: &mut Widths) {
        let Some(Changed {
            start,
            removed,
            added,
        }) = self.waiting.take()
        else {
            return;
        };
        // Un mot raccourci peut remonter sur la rangée d'avant.
        let first = self.row_at(start).saturating_sub(1);
        let after = self.starts.partition_point(|row| *row <= start + removed);
        let tail = self.starts.split_off(after);
        self.starts.truncate(first + 1);
        let moved = |row: usize| row - removed + added;
        let mut tail = tail.into_iter().map(moved).peekable();
        let mut at = self.starts[first];
        while let Some(next) = self.next_start(text, at, widths) {
            while tail.next_if(|row| *row < next).is_some() {}
            if next > start + added && tail.peek() == Some(&next) {
                // La suite n'a pas changé.
                self.starts.extend(tail);
                break;
            }
            self.starts.push(next);
            at = next;
        }
        spare_room::give_back(&mut self.starts);
        self.measure(text, widths);
    }

    /// Où commence la rangée suivante. Rien s'il n'y en a plus.
    fn next_start(&self, text: &str, start: usize, widths: &mut Widths) -> Option<usize> {
        let rest = &text[start..];
        if self.wrap.width.is_infinite() {
            return rest.find('\n').map(|at| start + at + 1);
        }
        let most = self.wrap.width.max(widths.letter) + ROUNDING;
        let mut width = 0.0;
        // Après le dernier espace. Pas celui d'un retrait : la rangée serait vide.
        let mut good_place = None;
        let mut has_word = false;
        let mut was_space = false;
        for (at, letter) in rest.char_indices() {
            match letter {
                '\n' => return Some(start + at + 1),
                '\r' => continue,
                _ => {}
            }
            let is_space = letter.is_whitespace();
            let next = width + widths.of(letter);
            if next > most && at > 0 {
                // Un espace après un mot dépasse sans se voir.
                let can_hang = is_space && has_word && !was_space && !self.wrap.cuts_anywhere;
                if !can_hang {
                    let place = good_place.filter(|_| !self.wrap.cuts_anywhere);
                    return Some(start + place.unwrap_or(at));
                }
            }
            width = next;
            if is_space && has_word {
                good_place = Some(at + letter.len_utf8());
            }
            has_word |= !is_space;
            was_space = is_space;
        }
        None
    }

    pub fn count(&self) -> usize {
        self.starts.len()
    }

    pub fn start(&self, row: usize) -> usize {
        self.starts[row]
    }

    /// La rangée qui contient cette place, ou qui y commence.
    pub fn row_at(&self, place: usize) -> usize {
        self.starts.partition_point(|start| *start <= place) - 1
    }

    /// Sans son retour à la ligne.
    pub fn range(&self, text: &str, row: usize) -> Range<usize> {
        let start = self.starts[row];
        let end = self.starts.get(row + 1).copied().unwrap_or(text.len());
        start..start + text[start..end].trim_end_matches(['\r', '\n']).len()
    }

    /// Vrai si la ligne continue sur la rangée suivante.
    pub fn is_cut(&self, text: &str, row: usize) -> bool {
        let next = self.starts.get(row + 1);
        next.is_some_and(|next| !text[..*next].ends_with('\n'))
    }

    pub fn starts_line(&self, text: &str, row: usize) -> bool {
        let start = self.starts[row];
        start == 0 || text[..start].ends_with('\n')
    }
}
