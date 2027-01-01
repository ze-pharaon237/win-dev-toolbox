//! Les couleurs d'un texte dans son champ (RG-504, RG-505). Elles ne changent jamais le texte (RG-506).

use std::{
    borrow::Cow,
    ops::Range,
    time::{Duration, Instant},
};

use eframe::egui::{FontId, TextFormat, Ui, Visuals, text::LayoutJob};

use crate::{
    core::{
        code_colors::{self, Carried, CodeToken},
        i18n::MEGABYTE,
        spare_room,
    },
    ui::theme::{self, Color},
};

#[cfg(test)]
#[path = "colors_test.rs"]
mod colors_test;

/// RG-506 : au-delà, un texte n'a pas de couleurs. C'est la taille maximale par défaut (RG-100).
const LONGEST_COLORED: usize = MEGABYTE;
/// RG-437, RG-506 : la part d'une image pour lire des couleurs.
const READING_TIME: Duration = Duration::from_millis(4);

/// Où finit chaque morceau du texte, en octets, et sa couleur. Dans l'ordre et sans trou.
pub type Pieces = Vec<(usize, Color)>;

/// RG-541 : la couleur d'une ligne entière, si l'outil la choisit. Il reçoit la ligne, et la couleur qu'il
/// a donnée à celle du dessus.
pub type LineColor = fn(&Visuals, &str, Option<Color>) -> Option<Color>;

/// Ce qui donne ses couleurs au texte.
#[derive(Clone, Copy, Default)]
pub enum Colors<'a> {
    #[default]
    None,
    /// Celles d'un langage, comme dans un bloc de code du bloc-notes.
    Code(&'static str),
    /// Celles d'un langage, sauf pour les lignes que l'outil colore lui-même.
    CodeExcept(&'static str, LineColor),
    /// Celles que l'outil calcule lui-même.
    Pieces(&'a dyn Fn(&Visuals, &str) -> Pieces),
}

/// Ce qui a été lu d'une ligne. Vide tant qu'elle ne l'a pas été.
struct ReadLine {
    /// En octets, sans le retour à la ligne.
    length: usize,
    read: Option<Read>,
}

struct Read {
    before: Carried,
    after: Carried,
    ends: Vec<(usize, CodeToken)>,
}

/// Les lignes d'un texte et leurs couleurs. Une frappe ne relit que la ligne changée, et les suivantes
/// seulement si leur sens change.
#[derive(Default)]
pub struct ReadLines {
    text: String,
    lines: Vec<ReadLine>,
    /// Combien de lignes sont sûres, depuis le début. Les autres gardent leurs anciennes couleurs en
    /// attendant.
    sure: usize,
    pieces: Pieces,
    theme: u64,
}

impl ReadLines {
    /// Garde les lignes du début et de la fin qui n'ont pas changé.
    fn update(&mut self, text: &str) {
        if self.text == text && !self.lines.is_empty() {
            return;
        }
        let same = |(a, b): &(u8, u8)| a == b;
        let (old, new) = (self.text.bytes(), text.bytes());
        let start = old.clone().zip(new.clone()).take_while(same).count();
        let most = self.text.len().min(text.len()) - start;
        let end = old.rev().zip(new.rev()).take(most).take_while(same).count();

        let mut at = 0;
        let first = self.lines.iter().take_while(|line| {
            at += line.length + 1;
            at <= start
        });
        let first = first.count();
        let kept_start: usize = self.lines[..first].iter().map(|line| line.length + 1).sum();
        let mut kept_end = 0;
        let last = self.lines[first..].iter().rev().take_while(|line| {
            // Avec le retour à la ligne qui la précède.
            let fits = kept_end + line.length < end;
            kept_end += if fits { line.length + 1 } else { 0 };
            fits
        });
        let last = self.lines.len() - last.count();
        let middle = &text[kept_start..text.len() - kept_end];
        let changed = middle.split('\n').map(|line| ReadLine {
            length: line.len(),
            read: None,
        });
        self.lines.splice(first..last, changed);
        self.sure = self.sure.min(first);
        spare_room::give_back(&mut self.lines);
        text.clone_into(&mut self.text);
        if self.text.capacity() / 4 > text.len() {
            self.text.shrink_to_fit();
        }
        self.pieces.clear();
    }

    /// Lit ce qui manque, sans dépasser `READING_TIME`. Rend vrai s'il en reste.
    fn read(&mut self, language: &str) -> bool {
        if self.sure == self.lines.len() {
            return false;
        }
        self.pieces.clear();
        let begun = Instant::now();
        let sure = &self.lines[..self.sure];
        let mut start: usize = sure.iter().map(|line| line.length + 1).sum();
        let last = sure.last().and_then(|line| line.read.as_ref());
        let mut before = last.map(|read| read.after.clone()).unwrap_or_default();
        for line in &mut self.lines[self.sure..] {
            let is_known = line.read.as_ref().is_some_and(|read| read.before == before);
            if !is_known {
                if begun.elapsed() > READING_TIME {
                    return true;
                }
                let text = &self.text[start..start + line.length];
                let mut ends = Vec::new();
                let after = code_colors::read_line(Some(language), text, &before, |end, token| {
                    ends.push((end, token));
                });
                line.read = Some(Read {
                    before,
                    after,
                    ends,
                });
            }
            before = line
                .read
                .as_ref()
                .map(|read| read.after.clone())
                .unwrap_or_default();
            start += line.length + 1;
            self.sure += 1;
        }
        false
    }

    /// Vide pour un texte sans couleurs.
    pub fn pieces(&mut self, ui: &Ui, colors: Colors<'_>, text: &str) -> Cow<'_, Pieces> {
        let visuals = ui.visuals();
        let (language, line_color) = match colors {
            Colors::Pieces(pieces) => return Cow::Owned(pieces(visuals, text)),
            Colors::Code(language) if text.len() <= LONGEST_COLORED => (language, None),
            Colors::CodeExcept(language, line_color) if text.len() <= LONGEST_COLORED => {
                (language, Some(line_color))
            }
            Colors::None | Colors::Code(_) | Colors::CodeExcept(..) => {
                *self = Self::default();
                return Cow::Owned(Pieces::new());
            }
        };
        self.update(text);
        if self.read(language) {
            ui.ctx().request_repaint();
        }
        if self.pieces.is_empty() || self.theme != theme::version(visuals) {
            self.theme = theme::version(visuals);
            self.pieces = self.join(visuals, line_color);
        }
        Cow::Borrowed(&self.pieces)
    }

    fn join(&self, visuals: &Visuals, line_color: Option<LineColor>) -> Pieces {
        let mut pieces = Pieces::new();
        let mut start = 0;
        let mut chosen = None;
        for line in &self.lines {
            let text = &self.text[start..start + line.length];
            chosen = line_color.and_then(|color| color(visuals, text, chosen));
            if chosen.is_none() {
                for (end, token) in line.read.iter().flat_map(|read| &read.ends) {
                    let color = theme::syntax_color(visuals, *token);
                    add(&mut pieces, start + end, color);
                }
            }
            // Le retour à la ligne, une ligne pas encore lue, ou une ligne colorée par l'outil.
            start += line.length + 1;
            let color = chosen.unwrap_or(visuals.text_color());
            add(&mut pieces, start.min(self.text.len()), color);
        }
        pieces
    }
}

/// Des morceaux voisins de même couleur n'en font qu'un.
fn add(pieces: &mut Pieces, end: usize, color: Color) {
    match pieces.last_mut() {
        Some((last, _)) if *last == end => {}
        Some((last, same)) if *same == color => *last = end,
        _ => pieces.push((end, color)),
    }
}

/// La partie `range` du texte, prête à afficher.
pub fn job(
    text: &str,
    range: Range<usize>,
    pieces: &Pieces,
    font: &FontId,
    color: Color,
) -> LayoutJob {
    let mut job = LayoutJob::default();
    let first = pieces.partition_point(|(end, _)| *end <= range.start);
    let mut start = range.start;
    for (end, color) in &pieces[first..] {
        if start >= range.end {
            break;
        }
        let end = (*end).min(range.end);
        job.append(
            &text[start..end],
            0.0,
            TextFormat::simple(font.clone(), *color),
        );
        start = end;
    }
    if start < range.end || job.sections.is_empty() {
        let rest = &text[start..range.end.max(start)];
        job.append(rest, 0.0, TextFormat::simple(font.clone(), color));
    }
    job
}
