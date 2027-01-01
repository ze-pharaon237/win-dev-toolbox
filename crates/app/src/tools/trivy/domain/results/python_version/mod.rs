//! RG-642 : les versions de Python (PEP 440). « 1.0.dev1 », « 1.0rc1 », « 1.0 » puis « 1.0.post1 ».

use std::cmp::Ordering;

use super::version::{Number, number};

#[cfg(test)]
#[path = "python_version_test.rs"]
mod python_version_test;

/// `derive(Ord)` compare les champs un par un, dans cet ordre.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct PythonVersion {
    /// Le « 1 » de « 1!2.0 ». Presque toujours absent.
    epoch: Number,
    release: Vec<Number>,
    before: Before,
    /// « .post1 ». `None` est avant toute valeur.
    after: Option<Number>,
    dev: Dev,
    /// Ce qui suit « + » : un nombre est après un mot.
    local: Vec<(bool, Number, String)>,
}

/// Dans l'ordre : une variante est avant celles qui la suivent.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Before {
    /// « 1.0.dev1 » est avant « 1.0a1 ».
    OnlyDev,
    Alpha(Number),
    Beta(Number),
    Candidate(Number),
    Nothing,
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Dev {
    Number(Number),
    Nothing,
}

pub fn compare(a: &str, b: &str) -> Ordering {
    read(a).0.cmp(&read(b).0)
}

/// Faux pour « 1.24.* » ou « =5.1 », que Trivy refuse.
pub fn is_valid(version: &str) -> bool {
    read(version).1
}

/// Lit aussi une version mal écrite, le mieux possible : elle a toujours une place dans l'ordre.
fn read(version: &str) -> (PythonVersion, bool) {
    let version = version.trim().to_lowercase();
    let version = version.strip_prefix('v').unwrap_or(&version);
    let (public, local) = version.split_once('+').unwrap_or((version, ""));
    let (epoch, mut rest) = public.split_once('!').unwrap_or(("0", public));
    let is_digit = |letter: char| letter.is_ascii_digit();
    let release = take(&mut rest, |letter| is_digit(letter) || letter == '.');
    let mut is_valid = release.starts_with(is_digit) && epoch.chars().all(is_digit);
    let mut release: Vec<_> = release
        .split('.')
        .filter(|part| !part.is_empty())
        .map(number)
        .collect();
    // « 1.0 » et « 1.0.0 » sont la même version.
    while release.last().is_some_and(|last| *last == number("0")) {
        release.pop();
    }
    let (mut before, mut after, mut dev) = (Before::Nothing, None, Dev::Nothing);
    while !rest.is_empty() {
        let separator = take(&mut rest, is_separator);
        let word = take(&mut rest, |letter| letter.is_ascii_alphabetic());
        if !word.is_empty() {
            take(&mut rest, is_separator);
        }
        let count = number(take(&mut rest, is_digit));
        match word {
            "a" | "alpha" => before = Before::Alpha(count),
            "b" | "beta" => before = Before::Beta(count),
            "c" | "rc" | "pre" | "preview" => before = Before::Candidate(count),
            "post" | "rev" | "r" => after = Some(count),
            "dev" => dev = Dev::Number(count),
            // « 1.0-1 » est « 1.0.post1 ».
            "" if separator == "-" && count != number("") => after = Some(count),
            _ => {
                is_valid = false;
                // Un caractère inconnu, comme « * » : sans cela, la boucle ne finirait pas.
                take_one(&mut rest);
            }
        }
    }
    if before == Before::Nothing && after.is_none() && dev != Dev::Nothing {
        before = Before::OnlyDev;
    }
    let local = local.split(is_separator).filter(|part| !part.is_empty());
    let local = local.map(|part| {
        let is_number = part.chars().all(is_digit);
        let count = number(if is_number { part } else { "" });
        (is_number, count, part.trim_start_matches('0').to_owned())
    });
    let version = PythonVersion {
        epoch: number(epoch),
        release,
        before,
        after,
        dev,
        local: local.collect(),
    };
    (version, is_valid)
}

fn is_separator(letter: char) -> bool {
    "-_.".contains(letter)
}

/// Retire du texte ses premiers caractères acceptés, et les rend.
fn take<'a>(text: &mut &'a str, is_taken: impl Fn(char) -> bool) -> &'a str {
    let end = text.find(|letter| !is_taken(letter));
    let (taken, rest) = text.split_at(end.unwrap_or(text.len()));
    *text = rest;
    taken
}

fn take_one(text: &mut &str) {
    let mut letters = text.chars();
    letters.next();
    *text = letters.as_str();
}
