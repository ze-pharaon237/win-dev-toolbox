//! RG-642 : les versions de CocoaPods, comparées comme celles de RubyGems. Un mot n'importe où annonce une
//! version d'essai : « 1.0.beta.2 » est avant « 1.0 ».

use std::cmp::Ordering;

use super::version::{Number, number};

#[cfg(test)]
#[path = "cocoapods_version_test.rs"]
mod cocoapods_version_test;

/// Dans l'ordre : un mot est avant un nombre.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Part {
    Word(String),
    Number(Number),
}

pub fn compare(a: &str, b: &str) -> Ordering {
    let (a, b) = (parts(a), parts(b));
    let zero = Part::Number(number("0"));
    // Ce qui manque à la plus courte vaut zéro.
    let length = a.len().max(b.len());
    let filled = |parts: Vec<Part>| {
        let missing = length - parts.len();
        let zeros = std::iter::repeat_n(zero.clone(), missing);
        parts.into_iter().chain(zeros)
    };
    filled(a).cmp(filled(b))
}

fn parts(version: &str) -> Vec<Part> {
    // « 1.0-rc1 » se lit « 1.0.pre.rc.1 ».
    let version = version.trim().replace('-', ".pre.");
    let mut parts: Vec<Part> = Vec::new();
    for piece in version.split(|letter: char| !letter.is_ascii_alphanumeric()) {
        let mut rest = piece;
        while let Some(first) = rest.chars().next() {
            let is_number = first.is_ascii_digit();
            let end = rest.find(|letter: char| letter.is_ascii_digit() != is_number);
            let (part, after) = rest.split_at(end.unwrap_or(rest.len()));
            if is_number {
                parts.push(Part::Number(number(part)));
            } else {
                // « 1.0.beta » et « 1.beta » sont la même version.
                if !parts.iter().any(|part| matches!(part, Part::Word(_))) {
                    drop_zeros(&mut parts);
                }
                parts.push(Part::Word(part.to_owned()));
            }
            rest = after;
        }
    }
    drop_zeros(&mut parts);
    parts
}

fn drop_zeros(parts: &mut Vec<Part>) {
    while parts.last() == Some(&Part::Number(number("0"))) {
        parts.pop();
    }
}
