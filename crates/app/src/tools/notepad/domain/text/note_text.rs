//! Le texte d'une note : des lignes, et rien d'autre (RG-323). Sans egui (RG-19).
//! Une ligne est partagée (`Arc`) avec l'historique et l'enregistrement : aucun ne la recopie.

use std::sync::Arc;

use super::{block_height::BlockHeight, line::Line, line_kind::LineKind};
use crate::core::spare_room;

/// Un endroit du texte, en octets dans sa ligne.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Place {
    pub line: usize,
    pub at: usize,
}

impl Place {
    pub fn new(line: usize, at: usize) -> Self {
        Self { line, at }
    }
}

pub type Lines = Vec<Arc<Line>>;

/// Toujours une ligne au moins, vide pour une note vide.
pub struct NoteText {
    lines: Lines,
    /// Sans les retours à la ligne. Tenu à jour, car le recompter prendrait trop longtemps.
    characters: usize,
    bytes: usize,
    /// RG-434 : ce qu'un long bloc de code montre.
    short_block: BlockHeight,
}

impl NoteText {
    pub fn new(mut lines: Lines) -> Self {
        if lines.is_empty() {
            lines.push(Arc::default());
        }
        Self {
            characters: characters(&lines),
            bytes: bytes(&lines),
            short_block: BlockHeight::default(),
            lines,
        }
    }

    pub fn lines(&self) -> &Lines {
        &self.lines
    }

    pub fn line(&self, index: usize) -> &Arc<Line> {
        &self.lines[index]
    }

    pub fn short_block(&self) -> BlockHeight {
        self.short_block
    }

    pub fn set_short_block(&mut self, height: BlockHeight) {
        self.short_block = height;
    }

    pub fn characters(&self) -> usize {
        self.characters
    }

    /// RG-586 : entre deux endroits, compté comme `characters`. Parcourt tout ce qui est entre les deux.
    pub fn characters_between(&self, start: Place, end: Place) -> usize {
        let lines = &self.lines[start.line..=end.line];
        let count = |(line, text): (usize, &str)| {
            let from = if line == start.line { start.at } else { 0 };
            let to = if line == end.line { end.at } else { text.len() };
            text[from..to].chars().count()
        };
        let texts = lines.iter().map(|line| line.text());
        (start.line..).zip(texts).map(count).sum()
    }

    pub fn bytes(&self) -> usize {
        self.bytes
    }

    /// Ce que le texte occupe en mémoire, à peu près.
    pub fn memory(&self) -> usize {
        self.lines.iter().map(|line| line.memory()).sum()
    }

    /// Avec les retours à la ligne.
    pub fn size(&self) -> usize {
        self.bytes + self.lines.len() - 1
    }

    pub fn is_empty(&self) -> bool {
        let first = &self.lines[0];
        self.lines.len() == 1 && first.text().is_empty() && *first.kind() == LineKind::Text
    }

    pub fn end(&self) -> Place {
        let last = self.lines.len() - 1;
        Place::new(last, self.lines[last].text().len())
    }

    /// Un endroit qui existe, pour une position gardée d'une autre version du texte (RG-355).
    pub fn nearest(&self, place: Place) -> Place {
        if place.line >= self.lines.len() {
            return self.end();
        }
        let text = self.lines[place.line].text();
        let mut at = place.at.min(text.len());
        while !text.is_char_boundary(at) {
            at -= 1;
        }
        Place::new(place.line, at)
    }

    /// Remplace des lignes entières, et rend les anciennes.
    pub fn splice(&mut self, start: usize, count: usize, new: Lines) -> Lines {
        self.characters += characters(&new);
        self.bytes += bytes(&new);
        let old: Lines = if count == new.len() {
            // Le cas d'une frappe : rien d'autre ne bouge.
            let places = self.lines[start..start + count].iter_mut();
            places
                .zip(new)
                .map(|(place, new)| std::mem::replace(place, new))
                .collect()
        } else {
            let old = self.lines.splice(start..start + count, new).collect();
            spare_room::give_back(&mut self.lines);
            old
        };
        self.characters -= characters(&old);
        self.bytes -= bytes(&old);
        old
    }

    /// Ce qui est entre deux endroits, mise en forme comprise.
    pub fn slice(&self, start: Place, end: Place) -> Lines {
        if start.line == end.line {
            return vec![Arc::new(self.lines[start.line].slice(start.at..end.at))];
        }
        let first = &self.lines[start.line];
        let mut lines = vec![Arc::new(first.slice(start.at..first.text().len()))];
        lines.extend(self.lines[start.line + 1..end.line].iter().cloned());
        lines.push(Arc::new(self.lines[end.line].slice(0..end.at)));
        lines
    }
}

fn characters(lines: &Lines) -> usize {
    lines.iter().map(|line| line.text().chars().count()).sum()
}

fn bytes(lines: &Lines) -> usize {
    lines.iter().map(|line| line.text().len()).sum()
}
