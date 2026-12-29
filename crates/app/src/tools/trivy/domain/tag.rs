//! Le tag des fichiers choisis (RG-247), et l'ordre des tags d'un projet (RG-262).

use std::cmp::Ordering;

#[cfg(test)]
#[path = "tag_test.rs"]
mod tag_test;

pub const DEFAULT_TAG: &str = "latest";

/// Le tag saisi, ou `latest` s'il est vide. `None` : il contient un caractère interdit.
pub fn parse(text: &str) -> Option<&str> {
    let is_allowed = |char: char| char.is_ascii_alphanumeric() || ".-_".contains(char);
    match text.trim() {
        "" => Some(DEFAULT_TAG),
        tag if tag.chars().all(is_allowed) => Some(tag),
        _ => None,
    }
}

/// `latest`, puis du plus récent au plus ancien : `1.10` avant `1.9`.
pub fn newest_first(a: &str, b: &str) -> Ordering {
    let is_older = |tag: &str| tag != DEFAULT_TAG;
    is_older(a)
        .cmp(&is_older(b))
        .then_with(|| by_version(b, a))
        .then_with(|| a.cmp(b))
}

/// Compare morceau par morceau : les nombres par leur valeur, le reste comme du texte.
fn by_version(mut a: &str, mut b: &str) -> Ordering {
    loop {
        match (a.is_empty(), b.is_empty()) {
            (true, true) => return Ordering::Equal,
            // « 1.0-rc1 » vient avant « 1.0 », mais « 1.0.1 » après.
            (true, false) if b.starts_with('-') => return Ordering::Greater,
            (false, true) if a.starts_with('-') => return Ordering::Less,
            (true, false) => return Ordering::Less,
            (false, true) => return Ordering::Greater,
            (false, false) => {}
        }
        let (first, second) = (next_part(&mut a), next_part(&mut b));
        let is_number = |part: &str| part.starts_with(|char: char| char.is_ascii_digit());
        let order = if is_number(first) && is_number(second) {
            // Sans les convertir : un nombre peut avoir n'importe quelle longueur.
            let [first, second] = [first, second].map(|part| part.trim_start_matches('0'));
            (first.len().cmp(&second.len())).then_with(|| first.cmp(second))
        } else {
            first.cmp(second)
        };
        if order.is_ne() {
            return order;
        }
    }
}

/// Retire du texte ses premiers caractères de même nature : des chiffres, ou autre chose.
fn next_part<'a>(text: &mut &'a str) -> &'a str {
    let starts_with_digit = text.starts_with(|char: char| char.is_ascii_digit());
    let end = text.find(|char: char| char.is_ascii_digit() != starts_with_digit);
    let (part, rest) = text.split_at(end.unwrap_or(text.len()));
    *text = rest;
    part
}
