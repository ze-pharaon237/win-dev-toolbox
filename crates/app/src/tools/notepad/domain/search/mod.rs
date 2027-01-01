//! Chercher dans une note, sans tenir compte des majuscules ni des accents (F-73, RG-364, RG-365).
//! Sans egui (RG-19).

use std::{ops::Range, sync::Arc};

use super::text::{
    line::Line,
    note_text::{Lines, Place},
};
use crate::core::worker::{Cancel, Cancelled};

#[cfg(test)]
#[path = "search_test.rs"]
mod search_test;

/// RG-426 : au-delà, les résultats ne sont plus comptés. Ménage la mémoire.
pub const MOST: usize = 10_000;
/// Une annulation est vue toutes les tant de lignes.
const LINES_PER_CHECK: usize = 1000;

/// Un résultat, dans une seule ligne.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Found {
    pub line: usize,
    pub start: usize,
    pub end: usize,
}

impl Found {
    pub fn start(self) -> Place {
        Place::new(self.line, self.start)
    }

    pub fn end(self) -> Place {
        Place::new(self.line, self.end)
    }
}

/// Ce que je cherche.
#[derive(Clone, Debug)]
pub struct Query {
    /// En minuscules et sans accent.
    letters: Vec<char>,
}

impl Query {
    /// Rien si le texte est vide.
    pub fn new(text: &str) -> Option<Self> {
        let letters: Vec<char> = folded(text).into_iter().map(|each| each.letter).collect();
        (!letters.is_empty()).then_some(Self { letters })
    }

    pub fn is_in(&self, text: &str) -> bool {
        let mut is_found = false;
        self.each_in(text, |_| {
            is_found = true;
            false
        });
        is_found
    }

    /// Les résultats, sans chevauchement. S'arrête quand `add` rend faux.
    fn each_in(&self, text: &str, mut add: impl FnMut(Range<usize>) -> bool) {
        if text.is_ascii() {
            return self.each_in_ascii(text.as_bytes(), add);
        }
        let letters = folded(text);
        let count = self.letters.len();
        let mut at = 0;
        while at + count <= letters.len() {
            let found = &letters[at..at + count];
            if !found
                .iter()
                .map(|each| each.letter)
                .eq(self.letters.iter().copied())
            {
                at += 1;
                continue;
            }
            if !add(found[0].start..found[count - 1].end) {
                return;
            }
            at += count;
        }
    }

    /// Le cas courant d'un log ou d'un code, sans rien recopier.
    fn each_in_ascii(&self, text: &[u8], mut add: impl FnMut(Range<usize>) -> bool) {
        let count = self.letters.len();
        let mut at = 0;
        while at + count <= text.len() {
            let found = &text[at..at + count];
            let letters = found
                .iter()
                .map(|byte| char::from(byte.to_ascii_lowercase()));
            if !letters.eq(self.letters.iter().copied()) {
                at += 1;
                continue;
            }
            if !add(at..at + count) {
                return;
            }
            at += count;
        }
    }
}

/// Un caractère simplifié, et sa place dans le texte d'origine.
struct Folded {
    letter: char,
    start: usize,
    end: usize,
}

fn folded(text: &str) -> Vec<Folded> {
    let mut letters: Vec<Folded> = Vec::with_capacity(text.len());
    for (start, letter) in text.char_indices() {
        let end = start + letter.len_utf8();
        // Un accent séparé fait partie de la lettre d'avant.
        if matches!(letter, '\u{300}'..='\u{36f}') {
            if let Some(last) = letters.last_mut() {
                last.end = end;
            }
            continue;
        }
        for lower in letter.to_lowercase() {
            if matches!(lower, '\u{300}'..='\u{36f}') {
                continue;
            }
            let (first, second) = without_accent(lower);
            for letter in [Some(first), second].into_iter().flatten() {
                letters.push(Folded { letter, start, end });
            }
        }
    }
    letters
}

/// Les lettres latines, en minuscules. Une ligature en donne deux.
fn without_accent(letter: char) -> (char, Option<char>) {
    let simple = match letter {
        _ if letter.is_ascii() => letter,
        'à'..='å' | 'ā' | 'ă' | 'ą' | 'ǎ' => 'a',
        'ç' | 'ć' | 'ĉ' | 'ċ' | 'č' => 'c',
        'ď' | 'đ' => 'd',
        'è'..='ë' | 'ē' | 'ĕ' | 'ė' | 'ę' | 'ě' => 'e',
        'ĝ' | 'ğ' | 'ġ' | 'ģ' => 'g',
        'ĥ' | 'ħ' => 'h',
        'ì'..='ï' | 'ĩ' | 'ī' | 'ĭ' | 'į' | 'ı' => 'i',
        'ĵ' => 'j',
        'ķ' => 'k',
        'ĺ' | 'ļ' | 'ľ' | 'ŀ' | 'ł' => 'l',
        'ñ' | 'ń' | 'ņ' | 'ň' => 'n',
        'ò'..='ö' | 'ø' | 'ō' | 'ŏ' | 'ő' => 'o',
        'ŕ' | 'ŗ' | 'ř' => 'r',
        'ś' | 'ŝ' | 'ş' | 'š' | 'ș' => 's',
        'ţ' | 'ť' | 'ŧ' | 'ț' => 't',
        'ù'..='ü' | 'ũ' | 'ū' | 'ŭ' | 'ů' | 'ű' | 'ų' => 'u',
        'ŵ' => 'w',
        'ý' | 'ÿ' | 'ŷ' => 'y',
        'ź' | 'ż' | 'ž' => 'z',
        // Celle de Windows, et celle du clavier.
        '’' => '\'',
        '\u{a0}' | '\u{202f}' => ' ',
        'œ' => return ('o', Some('e')),
        'æ' => return ('a', Some('e')),
        'ß' => return ('s', Some('s')),
        _ => letter,
    };
    (simple, None)
}

/// Tous les résultats, dans l'ordre de la note, jusqu'à `MOST`.
pub fn find(lines: &Lines, query: &Query, cancel: &Cancel) -> Result<Vec<Found>, Cancelled> {
    let mut all = Vec::new();
    for (at, line) in lines.iter().enumerate() {
        if at.is_multiple_of(LINES_PER_CHECK) {
            cancel.check()?;
        }
        add_line(&mut all, at, line, query);
        if all.len() == MOST {
            break;
        }
    }
    Ok(all)
}

fn add_line(all: &mut Vec<Found>, line: usize, text: &Arc<Line>, query: &Query) {
    query.each_in(text.text(), |Range { start, end }| {
        all.push(Found { line, start, end });
        all.len() < MOST
    });
}
