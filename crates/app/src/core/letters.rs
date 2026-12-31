//! Aller d'un caractère ou d'un mot à l'autre. Sans egui (RG-19). Les places sont en octets.

use std::ops::Range;

#[cfg(test)]
#[path = "letters_test.rs"]
mod letters_test;

const JOINER: char = '\u{200d}';

/// Se dessine avec le caractère d'avant : un accent séparé, une variante ou une couleur d'emoji.
fn continues(letter: char) -> bool {
    matches!(letter,
        '\u{300}'..='\u{36f}' | '\u{20d0}'..='\u{20ff}' | '\u{fe00}'..='\u{fe0f}'
        | '\u{1f3fb}'..='\u{1f3ff}' | JOINER)
}

/// Un drapeau est fait de deux de ces lettres.
fn is_flag_part(letter: char) -> bool {
    matches!(letter, '\u{1f1e6}'..='\u{1f1ff}')
}

/// La place juste après le caractère qui commence à `at`, tel qu'on le voit à l'écran.
pub fn next(text: &str, at: usize) -> usize {
    let mut letters = text[at..].chars();
    let Some(first) = letters.next() else {
        return at;
    };
    let mut end = at + first.len_utf8();
    let mut last = first;
    let mut flag_parts = usize::from(is_flag_part(first));
    for letter in letters {
        let ends_flag = flag_parts == 1 && is_flag_part(letter);
        if !continues(letter) && last != JOINER && !ends_flag {
            break;
        }
        flag_parts += usize::from(is_flag_part(letter));
        end += letter.len_utf8();
        last = letter;
    }
    end
}

pub fn previous(text: &str, at: usize) -> usize {
    let mut letters = text[..at].chars().rev().peekable();
    let mut start = at;
    let mut takes_flag = true;
    while let Some(letter) = letters.next() {
        start -= letter.len_utf8();
        let before = letters.peek().copied();
        if continues(letter) || before == Some(JOINER) {
            continue;
        }
        if takes_flag && is_flag_part(letter) && before.is_some_and(is_flag_part) {
            takes_flag = false;
            continue;
        }
        break;
    }
    start
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Word,
    Space,
    Other,
}

fn kind(letter: char) -> Kind {
    if letter.is_alphanumeric() || letter == '_' || continues(letter) {
        Kind::Word
    } else if letter.is_whitespace() {
        Kind::Space
    } else {
        Kind::Other
    }
}

fn end_of(text: &str, at: usize, wanted: Kind) -> usize {
    let rest = &text[at..];
    at + rest
        .find(|letter| kind(letter) != wanted)
        .unwrap_or(rest.len())
}

fn start_of(text: &str, at: usize, wanted: Kind) -> usize {
    let mut letters = text[..at].char_indices().rev();
    let before = letters.find(|(_, letter)| kind(*letter) != wanted);
    before.map_or(0, |(place, letter)| place + letter.len_utf8())
}

/// Le début du mot suivant, comme dans Windows.
pub fn next_word(text: &str, at: usize) -> usize {
    let Some(first) = text[at..].chars().next() else {
        return at;
    };
    let end = end_of(text, at, kind(first));
    end_of(text, end, Kind::Space)
}

/// Le début de ce mot, ou du précédent.
pub fn previous_word(text: &str, at: usize) -> usize {
    let at = start_of(text, at, Kind::Space);
    match text[..at].chars().next_back() {
        Some(last) => start_of(text, at, kind(last)),
        None => at,
    }
}

/// RG-324 : le mot d'un double-clic. À la fin de la ligne, celui d'avant.
pub fn word_around(text: &str, at: usize) -> Range<usize> {
    let after = text[at..].chars().next().map(kind);
    let before = text[..at].chars().next_back().map(kind);
    let wanted = match (before, after) {
        (Some(Kind::Word), _) | (_, None) => before,
        _ => after,
    };
    match wanted {
        Some(wanted) => start_of(text, at, wanted)..end_of(text, at, wanted),
        None => at..at,
    }
}
