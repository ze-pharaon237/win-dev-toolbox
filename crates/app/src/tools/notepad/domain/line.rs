//! Une ligne de la note : son type, son niveau, son texte et sa mise en forme, au caractère près
//! (RG-323, RG-329, RG-333), et ses liens (RG-348).
//! Sans egui (RG-19). Les places sont en octets, toujours entre deux caractères.

use std::{ops::Range, sync::Arc};

use super::{
    line_kind::LineKind,
    style::{Size, Style},
};

#[cfg(test)]
#[path = "line_test.rs"]
mod line_test;

/// L'adresse d'un lien. Partagée entre les morceaux du même lien, et avec l'historique.
pub type Address = Arc<str>;

/// Des caractères voisins qui ont la même mise en forme et le même lien.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Run {
    length: usize,
    style: Style,
    link: Option<Address>,
}

/// Un morceau de la ligne, tel qu'on le lit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part<'a> {
    pub range: Range<usize>,
    pub style: Style,
    /// RG-348 : seulement un lien mis sur un texte. Une adresse écrite telle quelle est reconnue par
    /// `links.rs`.
    pub link: Option<&'a Address>,
}

/// Deux lignes égales à l'écran sont égales ici : deux morceaux voisins sont toujours différents, et
/// une ligne sans mise en forme n'a aucun morceau, pour ménager la mémoire.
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
        let links = self.runs.iter().filter_map(|run| run.link.as_deref());
        size_of::<Self>()
            + self.text.len()
            + self.runs.len() * size_of::<Run>()
            + links.map(str::len).sum::<usize>()
    }

    /// Ajoute un texte à la fin.
    pub fn push(&mut self, text: &str, style: Style) {
        self.push_part(text, style, None);
    }

    fn push_part(&mut self, text: &str, style: Style, link: Option<&Address>) {
        if text.is_empty() {
            return;
        }
        if self.kind.is_code() {
            self.text.push_str(text);
            return;
        }
        let is_plain = style == Style::default() && link.is_none();
        if self.runs.is_empty() && !is_plain && !self.text.is_empty() {
            self.runs.push(Run {
                length: self.text.len(),
                style: Style::default(),
                link: None,
            });
        }
        let stays_plain = self.runs.is_empty() && is_plain;
        self.text.push_str(text);
        if stays_plain {
            return;
        }
        match self.runs.last_mut() {
            Some(last) if last.style == style && last.link.as_ref() == link => {
                last.length += text.len();
            }
            _ => self.runs.push(Run {
                length: text.len(),
                style,
                link: link.cloned(),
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
        for part in other.parts() {
            self.push_part(&other.text[part.range], part.style, part.link);
        }
    }

    /// Les morceaux de même mise en forme et de même lien, dans l'ordre. Aucun pour une ligne vide.
    pub fn parts(&self) -> impl Iterator<Item = Part<'_>> {
        let plain = (self.runs.is_empty() && !self.text.is_empty())
            .then(|| (self.text.len(), Style::default(), None));
        let runs = self.runs.iter();
        let runs = runs.map(|run| (run.length, run.style, run.link.as_ref()));
        let mut start = 0;
        runs.chain(plain).map(move |(length, style, link)| {
            let range = start..start + length;
            start = range.end;
            Part { range, style, link }
        })
    }

    /// Ceux qui touchent `wanted`, coupés à ses bords.
    pub fn parts_in(&self, wanted: Range<usize>) -> impl Iterator<Item = Part<'_>> {
        self.parts()
            .skip_while({
                let start = wanted.start;
                move |part| part.range.end <= start
            })
            .take_while({
                let end = wanted.end;
                move |part| part.range.start < end
            })
            .map(move |part| Part {
                range: part.range.start.max(wanted.start)..part.range.end.min(wanted.end),
                ..part
            })
    }

    /// Comme `parts`, sans les liens.
    pub fn runs(&self) -> impl Iterator<Item = (Range<usize>, Style)> + '_ {
        self.parts().map(|part| (part.range, part.style))
    }

    pub fn runs_in(&self, wanted: Range<usize>) -> impl Iterator<Item = (Range<usize>, Style)> {
        self.parts_in(wanted).map(|part| (part.range, part.style))
    }

    /// Une partie de la ligne, du même type.
    pub fn slice(&self, range: Range<usize>) -> Self {
        let mut line = Self::empty(self.kind.clone(), self.level);
        for part in self.parts_in(range) {
            line.push_part(&self.text[part.range], part.style, part.link);
        }
        line
    }

    /// Une copie où `change` s'applique exactement à ces caractères (RG-329).
    pub fn restyled(&self, range: Range<usize>, change: impl Fn(Style) -> Style) -> Self {
        let mut line = self.slice(0..range.start);
        for part in self.parts_in(range.clone()) {
            line.push_part(&self.text[part.range], change(part.style), part.link);
        }
        line.append(&self.slice(range.end..self.text.len()));
        line
    }

    /// RG-348 : une copie où ces caractères mènent à `link`, ou à rien.
    pub fn linked(&self, range: Range<usize>, link: Option<&Address>) -> Self {
        let mut line = self.slice(0..range.start);
        for part in self.parts_in(range.clone()) {
            line.push_part(&self.text[part.range], part.style, link);
        }
        line.append(&self.slice(range.end..self.text.len()));
        line
    }

    /// Le lien mis sur le caractère qui commence à `at`, et tout ce qu'il couvre.
    pub fn link_at(&self, at: usize) -> Option<(Range<usize>, &Address)> {
        let mut found: Option<(Range<usize>, &Address)> = None;
        for part in self.parts() {
            match (&mut found, part.link) {
                // Le même lien peut avoir plusieurs mises en forme.
                (Some((range, address)), Some(link)) if *address == link => {
                    range.end = part.range.end;
                }
                (Some((range, _)), _) if range.contains(&at) => break,
                (_, link) => found = link.map(|link| (part.range, link)),
            }
        }
        found.filter(|(range, _)| range.contains(&at))
    }

    /// RG-446 : la même ligne, sans ce que le Markdown n'a pas. Rien si elle convient déjà. La taille du premier
    /// caractère d'un texte est celle de toute la ligne : c'est un titre.
    pub fn markdown_only(&self) -> Option<Self> {
        let kind = match self.kind {
            LineKind::Accordion(_) => LineKind::Text,
            _ => self.kind.clone(),
        };
        let first = self.runs.first().map(|run| run.style.size);
        let size = first.filter(|size| kind == LineKind::Text && *size != Size::Small);
        let size = size.unwrap_or_default();
        let kept = |style: Style| Style {
            color: None,
            highlight: None,
            size,
            ..style
        };
        if kind == self.kind && self.runs.iter().all(|run| run.style == kept(run.style)) {
            return None;
        }
        let whole = 0..self.text.len();
        Some(self.restyled(whole, kept).with(kind, self.level))
    }

    /// RG-538 : le niveau de titre d'un texte, si toute la ligne l'a.
    pub fn title_level(&self) -> Option<usize> {
        let size = self.runs.first()?.style.size;
        let is_whole =
            self.kind == LineKind::Text && self.runs.iter().all(|run| run.style.size == size);
        size.title_level().filter(|_| is_whole)
    }

    /// Du caractère juste avant `at`. Au début de la ligne, du premier.
    pub fn style_before(&self, at: usize) -> Style {
        let run = self.runs().find(|(range, _)| at <= range.end);
        run.map(|(_, style)| style).unwrap_or_default()
    }

    /// Ce que deux lignes ont en commun, au début et à la fin, texte et mise en forme. Sert à ne pas
    /// remettre en page toute une ligne très longue. Un lien compte comme une mise en forme.
    pub fn common_ends(&self, other: &Self) -> (usize, usize) {
        let shortest = self.text.len().min(other.text.len());
        let mut start = common_start(self.text.as_bytes(), other.text.as_bytes());
        for (mine, its) in self.parts().zip(other.parts()) {
            if (mine.style, mine.link) != (its.style, its.link) {
                start = start.min(mine.range.start);
                break;
            }
            if mine.range.end != its.range.end {
                start = start.min(mine.range.end.min(its.range.end));
                break;
            }
        }
        while !self.text.is_char_boundary(start) {
            start -= 1;
        }
        let mut end = common_end(self.text.as_bytes(), other.text.as_bytes());
        let (mut my_end, mut its_end) = (0, 0);
        for (mine, its) in self.runs.iter().rev().zip(other.runs.iter().rev()) {
            if (mine.style, &mine.link) != (its.style, &its.link) {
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
