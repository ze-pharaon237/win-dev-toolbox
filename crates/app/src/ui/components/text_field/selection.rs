//! La sélection d'un champ, et les déplacements du curseur dans le texte. Les places sont en octets.

use std::ops::Range;

use crate::core::letters;

#[cfg(test)]
#[path = "selection_test.rs"]
mod selection_test;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Selection {
    /// Là où elle a commencé.
    pub origin: usize,
    /// Le côté qui bouge.
    pub cursor: usize,
}

impl Selection {
    pub fn is_empty(self) -> bool {
        self.origin == self.cursor
    }

    pub fn range(self) -> Range<usize> {
        self.origin.min(self.cursor)..self.origin.max(self.cursor)
    }

    /// L'outil a remplacé le texte : les deux côtés restent dedans, entre deux lettres.
    pub fn stay_inside(&mut self, text: &str) {
        for place in [&mut self.origin, &mut self.cursor] {
            *place = (*place).min(text.len());
            while !text.is_char_boundary(*place) {
                *place -= 1;
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reach {
    Letter,
    Word,
}

/// Une fin de ligne se passe en une fois, même celle de Windows. Un mot s'arrête au bout de sa ligne.
pub fn after(text: &str, at: usize, reach: Reach) -> usize {
    let rest = &text[at..];
    if rest.starts_with("\r\n") {
        return at + 2;
    }
    if rest.starts_with('\n') {
        return at + 1;
    }
    match reach {
        Reach::Letter => letters::next(text, at),
        Reach::Word => {
            let line = line_around(text, at);
            line.start + letters::next_word(&text[line.clone()], at - line.start)
        }
    }
}

pub fn before(text: &str, at: usize, reach: Reach) -> usize {
    let head = &text[..at];
    if head.ends_with('\n') {
        return at - if head.ends_with("\r\n") { 2 } else { 1 };
    }
    match reach {
        Reach::Letter => letters::previous(text, at),
        Reach::Word => {
            let line = line_around(text, at);
            line.start + letters::previous_word(&text[line.clone()], at - line.start)
        }
    }
}

/// RG-632 : le mot d'un double-clic.
pub fn word_around(text: &str, at: usize) -> Range<usize> {
    let line = line_around(text, at);
    let word = letters::word_around(&text[line.clone()], at - line.start);
    line.start + word.start..line.start + word.end
}

/// Sans son retour à la ligne.
pub fn line_around(text: &str, at: usize) -> Range<usize> {
    let start = text[..at].rfind('\n').map_or(0, |place| place + 1);
    let end = text[at..].find('\n').map_or(text.len(), |place| at + place);
    let line = text[start..end].trim_end_matches('\r');
    start..(start + line.len()).max(at)
}
