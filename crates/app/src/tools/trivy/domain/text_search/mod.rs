//! Chercher dans un texte affiché, sans tenir compte des majuscules (RG-553, RG-659).

use std::ops::Range;

#[cfg(test)]
#[path = "text_search_test.rs"]
mod text_search_test;

/// Ce que je cherche, en minuscules.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextSearch {
    letters: Vec<char>,
}

impl TextSearch {
    /// Rien si le texte est vide.
    pub fn new(text: &str) -> Option<Self> {
        let letters = lowered(text.trim());
        (!letters.is_empty()).then_some(Self { letters })
    }

    /// Chaque endroit trouvé, en nombre de caractères, sans chevauchement.
    pub fn found_in(&self, text: &str) -> Vec<Range<usize>> {
        let text = lowered(text);
        let length = self.letters.len();
        let mut found = Vec::new();
        let mut at = 0;
        while at + length <= text.len() {
            if text[at..at + length] == self.letters {
                found.push(at..at + length);
                at += length;
            } else {
                at += 1;
            }
        }
        found
    }

    pub fn is_in(&self, text: &str) -> bool {
        !self.found_in(text).is_empty()
    }
}

/// Un texte coupé autour de ce qui est cherché : vrai pour ce qui est trouvé. `start` : sa place dans le
/// texte entier, où `found` a été cherché.
pub fn cut(text: &str, start: usize, found: &[Range<usize>]) -> Vec<(String, bool)> {
    let letters: Vec<char> = text.chars().collect();
    let inside = |at: usize| at.saturating_sub(start).min(letters.len());
    let mut pieces = Vec::new();
    let mut add = |range: Range<usize>, is_found: bool| {
        if !range.is_empty() {
            pieces.push((letters[range].iter().collect(), is_found));
        }
    };
    let mut at = 0;
    for range in found {
        let range = inside(range.start)..inside(range.end);
        add(at..range.start, false);
        at = range.end;
        add(range, true);
    }
    add(at..letters.len(), false);
    pieces
}

/// Une lettre pour une lettre, pour que les places restent justes : « İ » en donnerait deux.
fn lowered(text: &str) -> Vec<char> {
    let letters = text.chars();
    let lowered = letters.map(|letter| letter.to_lowercase().next().unwrap_or(letter));
    lowered.collect()
}
