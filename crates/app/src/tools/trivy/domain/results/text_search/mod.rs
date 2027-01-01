//! Chercher dans les textes d'un résultat, sans tenir compte des majuscules (RG-553).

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

/// Une lettre pour une lettre, pour que les places restent justes : « İ » en donnerait deux.
fn lowered(text: &str) -> Vec<char> {
    let letters = text.chars();
    let lowered = letters.map(|letter| letter.to_lowercase().next().unwrap_or(letter));
    lowered.collect()
}
