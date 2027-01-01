//! Contrôler, mettre en forme et parcourir un JSON sans jamais changer ses valeurs (RG-70, RG-94).
//! Sans egui (RG-19). `serde_json` ne fait que contrôler : relu par lui, un JSON perdrait un champ
//! en double et l'écriture exacte de ses nombres.

use std::{
    borrow::Cow,
    collections::{HashMap, hash_map::Entry},
    io::{self, Read},
};

use serde::{Deserialize as _, de::IgnoredAny};

use crate::core::worker::{Cancel, Cancelled};

#[cfg(test)]
#[path = "json_test.rs"]
mod json_test;

const INDENT: &str = "  ";
/// Entre deux contrôles d'annulation.
const STEP: usize = 4096;
/// Mis en forme, des milliers de listes imbriquées prendraient toute la mémoire.
const MAX_GROWTH: usize = 20;
/// Au-delà, une valeur ne peut être ni une date ni un algorithme : elle n'est pas recopiée.
const MAX_VALUE: usize = 64;

/// RG-93 : où se trouve l'erreur, à partir de 1. La colonne compte des caractères.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Position {
    pub line: usize,
    pub column: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Checked {
    Object,
    /// Du JSON, mais pas un objet entre accolades.
    Other,
    Invalid(Position),
}

pub fn check(text: &str, cancel: &Cancel) -> Result<Checked, Cancelled> {
    let source = Source {
        bytes: text.as_bytes(),
        cancel,
    };
    let mut deserializer = serde_json::Deserializer::from_reader(source);
    let result = IgnoredAny::deserialize(&mut deserializer).and_then(|_| deserializer.end());
    // Une annulation arrive ici comme une erreur de lecture.
    cancel.check()?;
    Ok(match result {
        Err(error) => Checked::Invalid(position(text, error.line(), error.column())),
        Ok(()) if text.trim_start().starts_with('{') => Checked::Object,
        Ok(()) => Checked::Other,
    })
}

/// Donne le texte par morceaux, et s'arrête si le calcul est annulé (RG-145).
struct Source<'a> {
    bytes: &'a [u8],
    cancel: &'a Cancel,
}

impl Read for Source<'_> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        // `serde_json` lit octet par octet : le contrôle n'a lieu que de temps en temps.
        if self.bytes.len().is_multiple_of(STEP) && self.cancel.check().is_err() {
            return Err(io::ErrorKind::Other.into());
        }
        self.bytes.read(buffer)
    }
}

/// `serde_json` compte des octets : avec un accent, la colonne serait fausse.
fn position(text: &str, line: usize, column: usize) -> Position {
    let line = line.max(1);
    let content = text.split('\n').nth(line - 1).unwrap_or_default();
    let before = content
        .char_indices()
        .take_while(|(index, _)| *index < column)
        .count();
    Position {
        line,
        column: before.max(1),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Open,
    Close,
    Comma,
    Colon,
    Text,
    /// Nombre, `true`, `false` ou `null`.
    Word,
}

struct Token<'a> {
    kind: Kind,
    /// Exactement comme dans le texte.
    text: &'a str,
    /// À partir de 1.
    line: usize,
}

/// Les morceaux d'un JSON déjà contrôlé, sans ses espaces.
struct Tokens<'a> {
    text: &'a str,
    at: usize,
    line: usize,
}

impl<'a> Tokens<'a> {
    fn new(text: &'a str) -> Self {
        Self {
            text,
            at: 0,
            line: 1,
        }
    }
}

impl<'a> Iterator for Tokens<'a> {
    type Item = Token<'a>;

    fn next(&mut self) -> Option<Token<'a>> {
        let bytes = self.text.as_bytes();
        while let Some(space) = bytes.get(self.at).filter(|b| b.is_ascii_whitespace()) {
            self.line += usize::from(*space == b'\n');
            self.at += 1;
        }
        let start = self.at;
        let kind = match bytes.get(start)? {
            b'{' | b'[' => Kind::Open,
            b'}' | b']' => Kind::Close,
            b',' => Kind::Comma,
            b':' => Kind::Colon,
            b'"' => Kind::Text,
            _ => Kind::Word,
        };
        self.at = match kind {
            Kind::Text => end_of_text(bytes, start),
            Kind::Word => {
                let ends = |b: &u8| b.is_ascii_whitespace() || b",:{}[]\"".contains(b);
                let length = bytes[start..].iter().position(ends);
                length.map_or(bytes.len(), |length| start + length)
            }
            _ => start + 1,
        };
        Some(Token {
            kind,
            text: &self.text[start..self.at],
            line: self.line,
        })
    }
}

/// La place juste après le guillemet fermant.
fn end_of_text(bytes: &[u8], start: usize) -> usize {
    let mut at = start + 1;
    while let Some(byte) = bytes.get(at) {
        match byte {
            b'"' => return at + 1,
            b'\\' => at += 2,
            _ => at += 1,
        }
    }
    bytes.len()
}

/// RG-70 : une valeur par ligne. `None` si le résultat serait démesuré.
pub fn pretty(text: &str, cancel: &Cancel) -> Result<Option<String>, Cancelled> {
    let limit = text.len().saturating_mul(MAX_GROWTH).max(STEP);
    let mut out = String::with_capacity(text.len() + text.len() / 2);
    let mut depth = 0_usize;
    let mut tokens = Tokens::new(text).peekable();
    let mut count = 0_usize;
    while let Some(token) = tokens.next() {
        count += 1;
        if count.is_multiple_of(STEP) {
            cancel.check()?;
        }
        match token.kind {
            Kind::Open => {
                out.push_str(token.text);
                // `{}` et `[]` restent sur une ligne.
                if let Some(close) = tokens.next_if(|next| next.kind == Kind::Close) {
                    out.push_str(close.text);
                } else {
                    depth += 1;
                    new_line(&mut out, depth);
                }
            }
            Kind::Close => {
                depth = depth.saturating_sub(1);
                new_line(&mut out, depth);
                out.push_str(token.text);
            }
            Kind::Comma => {
                out.push(',');
                new_line(&mut out, depth);
            }
            Kind::Colon => out.push_str(": "),
            Kind::Text | Kind::Word => out.push_str(token.text),
        }
        if out.len() > limit {
            return Ok(None);
        }
    }
    Ok(Some(out))
}

fn new_line(out: &mut String, depth: usize) {
    out.push('\n');
    for _ in 0..depth {
        out.push_str(INDENT);
    }
}

/// Le même JSON sans mise en forme, pour comparer deux textes (RG-109) et pour signer (RG-94).
pub fn compact(text: &str, cancel: &Cancel) -> Result<String, Cancelled> {
    let mut out = String::with_capacity(text.len());
    for (count, token) in Tokens::new(text).enumerate() {
        if count.is_multiple_of(STEP) {
            cancel.check()?;
        }
        out.push_str(token.text);
    }
    Ok(out)
}

/// Un champ du premier niveau, parmi ceux qui sont cherchés.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    pub name: &'static str,
    pub line: usize,
    /// Sa valeur, telle qu'elle est écrite. Vide pour une liste, un objet ou un long texte.
    pub value: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Findings {
    /// Les champs cherchés, dans l'ordre du texte.
    pub members: Vec<Member>,
    /// RG-71 : les lignes du premier champ présent deux fois au même niveau.
    pub duplicate: Option<(usize, usize)>,
    /// fix-0016 : la taille sans la mise en forme, en octets. C'est celle de `compact`.
    pub compact_size: usize,
}

/// Parcourt un JSON déjà contrôlé.
pub fn inspect(
    text: &str,
    wanted: &[&'static str],
    cancel: &Cancel,
) -> Result<Findings, Cancelled> {
    let mut findings = Findings::default();
    // Un élément par niveau ouvert : les champs déjà vus d'un objet, ou `None` pour une liste.
    let mut levels: Vec<Option<HashMap<Cow<'_, str>, usize>>> = Vec::new();
    let mut expects_name = false;
    let mut tokens = Tokens::new(text).peekable();
    let mut count = 0_usize;
    while let Some(token) = tokens.next() {
        count += 1;
        if count.is_multiple_of(STEP) {
            cancel.check()?;
        }
        findings.compact_size += token.text.len();
        match token.kind {
            Kind::Open => {
                expects_name = token.text == "{";
                levels.push(expects_name.then(HashMap::new));
            }
            Kind::Close => {
                levels.pop();
                expects_name = false;
            }
            Kind::Comma => expects_name = matches!(levels.last(), Some(Some(_))),
            Kind::Text if expects_name => {
                expects_name = false;
                let name = unescape(token.text);
                if levels.len() == 1
                    && let Some(known) = wanted.iter().find(|wanted| **wanted == name)
                {
                    tokens.next_if(|next| next.kind == Kind::Colon);
                    findings.members.push(member(known, tokens.peek()));
                }
                if let Some(Some(names)) = levels.last_mut() {
                    match names.entry(name) {
                        Entry::Vacant(place) => {
                            place.insert(token.line);
                        }
                        Entry::Occupied(first) => {
                            let lines = (*first.get(), token.line);
                            findings.duplicate.get_or_insert(lines);
                        }
                    }
                }
            }
            Kind::Colon | Kind::Text | Kind::Word => {}
        }
    }
    Ok(findings)
}

/// RG-90, RG-126 : change la valeur d'un champ du premier niveau d'un objet déjà contrôlé, ou
/// l'ajoute à la fin. Tout le reste est recopié tel quel. En double, c'est le dernier qui change :
/// c'est lui qui compte pour la plupart des bibliothèques (RG-71).
pub fn set_member(
    text: &str,
    name: &str,
    value: &str,
    cancel: &Cancel,
) -> Result<String, Cancelled> {
    let mut tokens = Tokens::new(text);
    let mut depth = 0_usize;
    let mut expects_name = false;
    let mut is_empty = true;
    // Le dernier nom lu est celui qui est cherché : sa valeur suit.
    let mut is_wanted = false;
    let mut value_start = 0;
    let mut found = None;
    let mut end = text.len();
    let mut count = 0_usize;
    while let Some(token) = tokens.next() {
        count += 1;
        if count.is_multiple_of(STEP) {
            cancel.check()?;
        }
        let place = tokens.at - token.text.len()..tokens.at;
        match token.kind {
            Kind::Open => {
                if depth == 1 {
                    value_start = place.start;
                }
                depth += 1;
                expects_name = depth == 1;
            }
            Kind::Close => {
                depth = depth.saturating_sub(1);
                if depth == 1 && std::mem::take(&mut is_wanted) {
                    found = Some(value_start..place.end);
                } else if depth == 0 {
                    end = place.start;
                }
            }
            Kind::Comma => expects_name = depth == 1,
            Kind::Text if expects_name => {
                expects_name = false;
                is_empty = false;
                is_wanted = unescape(token.text) == name;
            }
            Kind::Text | Kind::Word => {
                if depth == 1 && std::mem::take(&mut is_wanted) {
                    found = Some(place);
                }
            }
            Kind::Colon => {}
        }
    }
    let mut out = text.to_owned();
    match found {
        Some(place) => out.replace_range(place, value),
        None => {
            let comma = if is_empty { "" } else { "," };
            out.insert_str(end, &format!("{comma}\"{name}\":{value}"));
        }
    }
    Ok(out)
}

fn member(name: &'static str, value: Option<&Token<'_>>) -> Member {
    let text = match value {
        Some(token) if token.kind != Kind::Open && token.text.len() <= MAX_VALUE => token.text,
        _ => "",
    };
    Member {
        name,
        line: value.map_or(1, |token| token.line),
        value: text.to_owned(),
    }
}

/// `"a"` et `"\u0061"` sont le même texte. Rend le texte sans ses guillemets.
pub fn unescape(text: &str) -> Cow<'_, str> {
    if text.contains('\\')
        && let Ok(plain) = serde_json::from_str::<String>(text)
    {
        return Cow::Owned(plain);
    }
    Cow::Borrowed(text.trim_matches('"'))
}
