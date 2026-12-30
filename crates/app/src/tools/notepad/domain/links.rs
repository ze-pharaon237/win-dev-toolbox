//! Reconnaître une adresse (RG-348, RG-423). Sans egui (RG-19). Les places sont en octets.

use std::ops::Range;

use super::line::{Address, Line};

#[cfg(test)]
#[path = "links_test.rs"]
mod links_test;

const SCHEMES: [&str; 2] = ["https://", "http://"];
const AFTER_SCHEME: &str = "://";
/// Bien plus que les adresses des navigateurs. Évite de parcourir toute une ligne très longue.
const LONGEST: usize = 4096;
/// Après une adresse, dans une phrase.
const PUNCTUATION: [char; 10] = ['.', ',', ';', ':', '!', '?', '\'', '’', '…', '*'];
const BRACKETS: [(char, char); 3] = [('(', ')'), ('[', ']'), ('{', '}')];

/// Un lien sous le curseur ou sous la souris.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    pub range: Range<usize>,
    pub address: Address,
    /// Faux pour une adresse sans lien : il n'y a rien à enlever.
    pub is_put: bool,
}

/// `strip_prefix`, sans tenir compte des majuscules.
fn without_scheme(text: &str) -> Option<&str> {
    SCHEMES.iter().find_map(|scheme| {
        let start = text.get(..scheme.len())?;
        let is_scheme = start.eq_ignore_ascii_case(scheme);
        is_scheme.then(|| &text[scheme.len()..])
    })
}

fn is_allowed(letter: char) -> bool {
    !letter.is_whitespace() && !letter.is_control() && !matches!(letter, '<' | '>' | '"')
}

/// Ce qui peut être mis sur un texte.
pub fn is_address(text: &str) -> bool {
    text.len() <= LONGEST
        && without_scheme(text).is_some_and(|rest| !rest.is_empty() && rest.chars().all(is_allowed))
}

/// RG-424 : le dernier mot de ce texte est une adresse, peut-être pas encore finie.
pub fn ends_in_address(text: &str) -> bool {
    let word = text.rsplit(char::is_whitespace).next().unwrap_or_default();
    let mut places = word.match_indices(AFTER_SCHEME);
    places.any(|(at, _)| scheme_start(word, at).is_some())
}

/// Où commence l'adresse dont `://` est à `at`.
fn scheme_start(text: &str, at: usize) -> Option<usize> {
    SCHEMES.iter().find_map(|scheme| {
        let start = (at + AFTER_SCHEME.len()).checked_sub(scheme.len())?;
        let found = text.get(start..at + AFTER_SCHEME.len())?;
        let before = text[..start].chars().next_back();
        let is_word = before.is_some_and(char::is_alphanumeric);
        (found.eq_ignore_ascii_case(scheme) && !is_word).then_some(start)
    })
}

/// Les adresses écrites dans ce texte qui touchent `wanted`, entières. Le reste du texte n'est pas lu.
fn find(text: &str, wanted: &Range<usize>) -> Vec<Range<usize>> {
    let window = around(text, wanted);
    let part = &text[window.clone()];
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(at) = part[from..].find(AFTER_SCHEME) {
        let at = from + at;
        let after = at + AFTER_SCHEME.len();
        from = after;
        let Some(start) = scheme_start(part, at) else {
            continue;
        };
        let stops = |letter| !is_allowed(letter) || matches!(letter, '«' | '»' | '“' | '”' | '`');
        let end = part[after..]
            .find(stops)
            .map_or(part.len(), |end| after + end);
        let end = after + trimmed(&part[after..end]).len();
        if end > after {
            from = end;
            let range = window.start + start..window.start + end;
            if range.start < wanted.end && wanted.start < range.end {
                found.push(range);
            }
        }
    }
    found
}

/// L'adresse écrite telle quelle qui commence à `at`. Rend sa fin.
pub fn bare_address(text: &str, at: usize) -> Option<usize> {
    without_scheme(&text[at..])?;
    let found = find(text, &(at..at + 1));
    found
        .iter()
        .find(|range| range.start == at)
        .map(|range| range.end)
}

/// `wanted`, élargi aux mots entiers.
fn around(text: &str, wanted: &Range<usize>) -> Range<usize> {
    let mut first = wanted.start.saturating_sub(LONGEST);
    while !text.is_char_boundary(first) {
        first -= 1;
    }
    let mut last = (wanted.end + LONGEST).min(text.len());
    while !text.is_char_boundary(last) {
        last += 1;
    }
    let start = text[first..wanted.start].char_indices().rev();
    let mut start = start.skip_while(|(_, letter)| !letter.is_whitespace());
    let start = start
        .next()
        .map(|(at, letter)| first + at + letter.len_utf8());
    let end = text[wanted.end..last].find(char::is_whitespace);
    start.unwrap_or(first)..end.map_or(last, |end| wanted.end + end)
}

/// RG-423 : sans la ponctuation de la phrase, ni la parenthèse qui entoure l'adresse.
fn trimmed(address: &str) -> &str {
    let mut address = address;
    while let Some(last) = address.chars().next_back() {
        let count = |letter| address.chars().filter(|each| *each == letter).count();
        let is_outside = PUNCTUATION.contains(&last)
            || BRACKETS.iter().any(|(open, close)| {
                last == *open || (last == *close && count(*close) > count(*open))
            });
        if !is_outside {
            break;
        }
        address = &address[..address.len() - last.len_utf8()];
    }
    address
}

impl Line {
    /// Les adresses sans lien qui touchent cette partie. Pas dans du code.
    pub fn addresses(&self, wanted: &Range<usize>) -> Vec<Range<usize>> {
        if self.kind().is_code() {
            return Vec::new();
        }
        let mut found = find(self.text(), wanted);
        found.retain(|range| {
            let mut parts = self.parts_in(range.clone());
            parts.all(|part| part.link.is_none() && !part.style.code)
        });
        found
    }

    /// RG-423 : avec un lien sur chaque adresse de cette partie. Rien s'il n'y en a pas de nouvelle.
    pub fn with_addresses_linked(&self, wanted: &Range<usize>) -> Option<Self> {
        let found = self.addresses(wanted).into_iter();
        found.fold(None, |line, range| {
            let address: Address = self.text()[range.clone()].into();
            Some(line.as_ref().unwrap_or(self).linked(range, Some(&address)))
        })
    }

    /// RG-423 : le mot qui finit à `at` est une adresse. Celle qui était déjà un lien peut s'être allongée.
    pub fn with_word_linked(&self, at: usize) -> Option<Self> {
        let before = self.text().get(..at)?;
        let start = at.saturating_sub(LONGEST);
        let start = (start..=at).find(|start| before.is_char_boundary(*start))?;
        let word = before[start..].rsplit(char::is_whitespace).next()?;
        if word.is_empty() || self.kind().is_code() {
            return None;
        }
        let mut found = find(self.text(), &(at - word.len()..at)).into_iter();
        let range = found.rfind(|range| range.end <= at)?;
        let mut parts = self.parts_in(range.clone());
        let is_free = parts.all(|part| {
            let is_own = |link: &Address| self.own_address(part.range.start).as_ref() == Some(link);
            !part.style.code && part.link.is_none_or(is_own)
        });
        let address: Address = self.text()[range.clone()].into();
        let is_new = self.own_address(range.start).as_ref() != Some(&address);
        (is_free && is_new).then(|| self.linked(range, Some(&address)))
    }

    /// L'adresse du lien à cet endroit, si son texte est l'adresse elle-même.
    pub fn own_address(&self, at: usize) -> Option<Address> {
        let (range, address) = self.link_at(at)?;
        (self.text()[range] == **address).then(|| address.clone())
    }

    /// RG-423 : le texte de `changed` était l'adresse `old`. Le lien suit ce que j'y ai changé.
    pub fn with_address_followed(&self, changed: Range<usize>, old: &Address) -> Self {
        let mut line = self.clone();
        let mut at = changed.start;
        while at < changed.end {
            let Some((range, address)) = line.link_at(at) else {
                at += line.text()[at..].chars().next().map_or(1, char::len_utf8);
                continue;
            };
            let text = &line.text()[range.clone()];
            at = range.end;
            if address == old && text != &**old {
                let new = is_address(text).then(|| Address::from(text));
                line = line.linked(range, new.as_ref());
            }
        }
        line
    }

    /// Pour la bulle du lien (RG-422) : celui du caractère qui commence à `at`, ou l'adresse sans lien.
    pub fn any_link_at(&self, at: usize) -> Option<Link> {
        if at >= self.text().len() {
            return None;
        }
        if let Some((range, address)) = self.link_at(at) {
            return Some(Link {
                range,
                address: address.clone(),
                is_put: true,
            });
        }
        let mut found = self.addresses(&(at..at + 1)).into_iter();
        found.next().map(|range| Link {
            address: self.text()[range.clone()].into(),
            range,
            is_put: false,
        })
    }
}
