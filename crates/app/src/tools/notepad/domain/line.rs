//! Une ligne de la note : son type, son niveau, son texte et sa mise en forme, au caractère près
//! (RG-323, RG-329, RG-333).
//! Sans egui (RG-19). Les places sont en octets, toujours entre deux caractères.

use std::ops::Range;

use super::{line_kind::LineKind, style::Style};

#[cfg(test)]
#[path = "line_test.rs"]
mod line_test;

/// Des caractères voisins qui ont la même mise en forme.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Run {
    length: usize,
    style: Style,
}

/// Deux lignes égales à l'écran sont égales ici : deux morceaux voisins ont toujours une mise en forme
/// différente, et une ligne sans mise en forme n'a aucun morceau, pour ménager la mémoire.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Line {
    text: String,
    /// Toujours vide pour du code (RG-330).
    runs: Vec<Run>,
    kind: LineKind,
    /// RG-333 : 0 pour le premier niveau.
    level: u8,
}

impl Line {
    pub fn plain(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            ..Self::default()
        }
    }

    /// Une ligne vide de ce type.
    pub fn empty(kind: LineKind, level: u8) -> Self {
        Self::default().with(kind, level)
    }

    /// Le même texte, dans une ligne de ce type. RG-330 : du code n'a pas de mise en forme.
    pub fn with(mut self, kind: LineKind, level: u8) -> Self {
        if kind.is_code() {
            self.runs = Vec::new();
        }
        self.kind = kind;
        self.level = level;
        self
    }

    pub fn kind(&self) -> &LineKind {
        &self.kind
    }

    pub fn level(&self) -> u8 {
        self.level
    }

    pub fn set_level(&mut self, level: u8) {
        self.level = level;
    }

    pub fn styled(text: &str, style: Style) -> Self {
        let mut line = Self::default();
        line.push(text, style);
        line
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    /// Ce qu'elle occupe, à peu près.
    pub fn memory(&self) -> usize {
        size_of::<Self>() + self.text.len() + self.runs.len() * size_of::<Run>()
    }

    /// Ajoute un texte à la fin.
    pub fn push(&mut self, text: &str, style: Style) {
        if text.is_empty() {
            return;
        }
        if self.kind.is_code() {
            self.text.push_str(text);
            return;
        }
        if self.runs.is_empty() && style != Style::default() && !self.text.is_empty() {
            self.runs.push(Run {
                length: self.text.len(),
                style: Style::default(),
            });
        }
        let is_plain = self.runs.is_empty() && style == Style::default();
        self.text.push_str(text);
        if is_plain {
            return;
        }
        match self.runs.last_mut() {
            Some(last) if last.style == style => last.length += text.len(),
            _ => self.runs.push(Run {
                length: text.len(),
                style,
            }),
        }
    }

    /// Ajoute le texte d'une autre ligne. Le type et le niveau ne changent pas.
    pub fn append(&mut self, other: &Self) {
        if self.text.is_empty() && !self.kind.is_code() {
            self.text.clone_from(&other.text);
            self.runs.clone_from(&other.runs);
            return;
        }
        for (range, style) in other.runs() {
            self.push(&other.text[range], style);
        }
    }

    /// Les morceaux de même mise en forme, dans l'ordre. Aucun pour une ligne vide.
    pub fn runs(&self) -> impl Iterator<Item = (Range<usize>, Style)> + '_ {
        let plain = (self.runs.is_empty() && !self.text.is_empty()).then(|| Run {
            length: self.text.len(),
            style: Style::default(),
        });
        let mut start = 0;
        self.runs.iter().copied().chain(plain).map(move |run| {
            let range = start..start + run.length;
            start = range.end;
            (range, run.style)
        })
    }

    /// Ceux qui touchent `wanted`, coupés à ses bords.
    pub fn runs_in(&self, wanted: Range<usize>) -> impl Iterator<Item = (Range<usize>, Style)> {
        self.runs()
            .skip_while({
                let start = wanted.start;
                move |(range, _)| range.end <= start
            })
            .take_while({
                let end = wanted.end;
                move |(range, _)| range.start < end
            })
            .map(move |(range, style)| {
                let range = range.start.max(wanted.start)..range.end.min(wanted.end);
                (range, style)
            })
    }

    /// Une partie de la ligne, du même type.
    pub fn slice(&self, range: Range<usize>) -> Self {
        let mut line = Self::empty(self.kind.clone(), self.level);
        for (range, style) in self.runs_in(range) {
            line.push(&self.text[range], style);
        }
        line
    }

    /// Une copie où `change` s'applique exactement à ces caractères (RG-329).
    pub fn restyled(&self, range: Range<usize>, change: impl Fn(Style) -> Style) -> Self {
        let mut line = self.slice(0..range.start);
        for (part, style) in self.runs_in(range.clone()) {
            line.push(&self.text[part], change(style));
        }
        line.append(&self.slice(range.end..self.text.len()));
        line
    }

    /// Du caractère juste avant `at`. Au début de la ligne, du premier.
    pub fn style_before(&self, at: usize) -> Style {
        let run = self.runs().find(|(range, _)| at <= range.end);
        run.map(|(_, style)| style).unwrap_or_default()
    }

    /// Ce que deux lignes ont en commun, au début et à la fin, texte et mise en forme. Sert à ne pas
    /// remettre en page toute une ligne très longue.
    pub fn common_ends(&self, other: &Self) -> (usize, usize) {
        let shortest = self.text.len().min(other.text.len());
        let mut start = common_start(self.text.as_bytes(), other.text.as_bytes());
        for ((mine, my_style), (its, its_style)) in self.runs().zip(other.runs()) {
            if my_style != its_style {
                start = start.min(mine.start);
                break;
            }
            if mine.end != its.end {
                start = start.min(mine.end.min(its.end));
                break;
            }
        }
        while !self.text.is_char_boundary(start) {
            start -= 1;
        }
        let mut end = common_end(self.text.as_bytes(), other.text.as_bytes());
        let (mut my_end, mut its_end) = (0, 0);
        for (mine, its) in self.runs.iter().rev().zip(other.runs.iter().rev()) {
            if mine.style != its.style {
                end = end.min(my_end);
                break;
            }
            my_end += mine.length;
            its_end += its.length;
            if my_end != its_end {
                end = end.min(my_end.min(its_end));
                break;
            }
        }
        if self.runs.is_empty() != other.runs.is_empty() {
            end = 0;
        }
        end = end.min(shortest - start);
        while !self.text.is_char_boundary(self.text.len() - end) {
            end -= 1;
        }
        (start, end)
    }
}

/// Par blocs : comparer octet par octet se verrait sur une ligne de plusieurs Mo.
const BLOCK: usize = 4096;

fn common_start(a: &[u8], b: &[u8]) -> usize {
    let blocks = a.chunks(BLOCK).zip(b.chunks(BLOCK));
    let same = blocks.take_while(|(a, b)| a == b).map(|(a, _)| a.len());
    let start: usize = same.sum();
    let rest = a[start..].iter().zip(&b[start..]);
    start + rest.take_while(|(a, b)| a == b).count()
}

fn common_end(a: &[u8], b: &[u8]) -> usize {
    let blocks = a.rchunks(BLOCK).zip(b.rchunks(BLOCK));
    let same = blocks.take_while(|(a, b)| a == b).map(|(a, _)| a.len());
    let end: usize = same.sum();
    let (a, b) = (&a[..a.len() - end], &b[..b.len() - end]);
    let rest = a.iter().rev().zip(b.iter().rev());
    end + rest.take_while(|(a, b)| a == b).count()
}
