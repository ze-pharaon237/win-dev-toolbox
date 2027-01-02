//! Lire du Markdown venu d'ailleurs : collé (RG-440) ou dans un fichier. Sans egui (RG-19).
//! Chaque ligne du texte donne un élément, et un bloc de code en donne un seul. Ce qui n'a pas
//! d'équivalent ici reste un texte : tableaux, listes numérotées, images, HTML.

use std::{ops::Range, sync::Arc};

use super::{SPACES_PER_LEVEL, TASK_END, without_task_end};
use crate::tools::notepad::domain::text::{
    line::Line,
    line_kind::{CodeLine, LineKind},
    note_text::Lines,
    outline::{self, DEEPEST},
    style::{Formatting, Size, Style},
};

pub mod marks;

#[cfg(test)]
#[path = "markdown_reader_test.rs"]
mod markdown_reader_test;

const COLUMNS_PER_TAB: usize = 4;
/// Un texte en retrait d'autant, seul, est du code : ses marques n'ont pas de sens.
const CODE_INDENT: usize = 4;
const SHORTEST_FENCE: usize = 3;
/// Au-delà, une ligne garde ses marques : ce n'est pas un texte écrit à la main.
const LONGEST_MARKED: usize = 16 * 1024;

/// Une ligne du texte d'origine, ou un bloc de code entier.
#[derive(Debug)]
pub struct Element {
    pub lines: Vec<Line>,
    /// Les lignes d'origine.
    pub source: Range<usize>,
    /// Ce qui précède le texte dans sa ligne d'origine : le retrait et la marque. En octets.
    pub before: usize,
    /// Ce qui le suit : des espaces.
    pub after: usize,
}

struct Fence {
    mark: char,
    length: usize,
    /// En colonnes.
    indent: usize,
    code: CodeLine,
    level: u8,
}

#[derive(Default)]
struct Reader {
    elements: Vec<Element>,
    /// Où commence le texte de chaque puce ouverte, en colonnes.
    items: Vec<usize>,
    fence: Option<Fence>,
    /// Un bloc de code dans une citation.
    quoted_fence: Option<(char, usize)>,
    /// Combien de lignes vides attendent le niveau de ce qui les suit.
    blanks: usize,
    /// L'élément précédent était du code en retrait.
    is_after_code: bool,
    /// RG-794 : un texte collé. `[]` y est une tâche, comme à la frappe.
    has_short_tasks: bool,
}

/// Ce qu'une ligne contient, sa marque enlevée.
struct Read<'a> {
    kind: LineKind,
    text: &'a str,
    style: Style,
    is_literal: bool,
    is_title: bool,
}

impl Read<'_> {
    /// RG-792 : une ligne qui finit par `[]`. Rend vrai si c'en est une.
    fn end_task(&mut self) -> bool {
        let text = without_task_end(self.text).filter(|_| !self.is_literal);
        let Some(text) = text else { return false };
        (self.kind, self.text) = (LineKind::TASK, text);
        true
    }
}

/// RG-780, RG-794 : `[] ` au début de ce texte.
fn read_short_task(content: &str) -> Option<Read<'_>> {
    let text = content.strip_prefix(TASK_END)?;
    text.starts_with([' ', '\t']).then(|| Read {
        kind: LineKind::TASK,
        text: text.trim_start(),
        style: Style::default(),
        is_literal: false,
        is_title: false,
    })
}

/// Les lignes de tout un fichier.
pub fn read_lines(text: &str) -> Lines {
    let lines = read(text).into_iter().flat_map(|element| element.lines);
    let mut lines: Lines = lines.map(Arc::new).collect();
    outline::settle(None, &mut lines);
    lines
}

pub fn read(text: &str) -> Vec<Element> {
    read_with(Reader::default(), text)
}

/// RG-794 : un texte collé, avec les tâches que la frappe connaît aussi.
pub fn read_pasted(text: &str) -> Vec<Element> {
    let reader = Reader {
        has_short_tasks: true,
        ..Reader::default()
    };
    read_with(reader, text)
}

fn read_with(mut reader: Reader, text: &str) -> Vec<Element> {
    for (at, source) in text.split('\n').enumerate() {
        reader.add(at, source);
    }
    reader.close_fence();
    reader.elements
}

impl Reader {
    fn add(&mut self, at: usize, source: &str) {
        if self.fence.is_some() {
            return self.add_code(at, source);
        }
        if source.trim().is_empty() {
            self.blanks += 1;
            return self.push(at, vec![Line::default()], [0, source.len()]);
        }
        let columns = columns(source);
        while self.items.pop_if(|item| *item > columns).is_some() {}
        let base = self.items.last().copied().unwrap_or_default();
        let level = u8::try_from(self.items.len()).map_or(DEEPEST, |level| level.min(DEEPEST));
        let count = self.elements.len();
        let is_apart = self.blanks == count || self.blanks > 0 || self.is_after_code;
        for blank in &mut self.elements[count - self.blanks..] {
            blank.lines[0].set_level(level);
        }
        self.blanks = 0;

        let body = &source[without_columns(source, base)..];
        if self.has_short_tasks
            && let Some(read) = read_short_task(body.trim_start())
        {
            self.is_after_code = false;
            // Ce qui suit, deux espaces plus loin, est placé dessous (RG-780).
            self.items.push(columns + SPACES_PER_LEVEL);
            return self.push_read(at, source, &read, level);
        }
        self.is_after_code = is_apart && columns - base >= CODE_INDENT;
        if self.is_after_code {
            let line = linked(Line::plain(body)).with(LineKind::Text, level);
            return self.push(at, vec![line], [source.len() - body.len(), 0]);
        }
        let content = body.trim_start();
        if let Some(fence) = read_fence(content, columns, level) {
            self.fence = Some(fence);
            return self.push(at, Vec::new(), [source.len() - content.len(), 0]);
        }
        if let Some((kind, text)) = read_item(content) {
            // Quatre espaces au plus : au-delà, ce serait du code en retrait.
            let spaces = self::columns(&content[1..]);
            let spaces = if spaces > CODE_INDENT { 1 } else { spaces };
            let column = columns + 1 + spaces;
            self.items.push(column);
            if let Some(fence) = read_fence(text, column, (level + 1).min(DEEPEST)) {
                self.fence = Some(fence);
                let item = Line::empty(kind, level);
                return self.push(at, vec![item], [source.len() - text.len(), 0]);
            }
            let mut read = Read {
                kind,
                text,
                style: Style::default(),
                is_literal: false,
                is_title: false,
            };
            if self.has_short_tasks && read.kind == LineKind::Bullet {
                // À la frappe aussi, une puce devient une tâche.
                if let Some(task) = read_short_task(text) {
                    read = task;
                } else {
                    read.end_task();
                }
            }
            return self.push_read(at, source, &read, level);
        }
        let mut read = self.read_block(body, content);
        if self.has_short_tasks && read.kind == LineKind::Text && read.end_task() {
            self.items.push(columns + SPACES_PER_LEVEL);
        }
        self.push_read(at, source, &read, level);
    }

    fn read_block<'a>(&mut self, body: &'a str, content: &'a str) -> Read<'a> {
        let plain = |is_literal| Read {
            kind: LineKind::Text,
            text: body,
            style: Style::default(),
            is_literal,
            is_title: false,
        };
        if let Some(text) = read_quote(content) {
            let is_fence = self.is_quoted_code(text);
            return Read {
                kind: LineKind::Quote,
                text,
                style: Style::default(),
                is_literal: is_fence,
                is_title: false,
            };
        }
        self.quoted_fence = None;
        if is_rule(content) || content.starts_with('|') {
            return plain(true);
        }
        match read_title(content) {
            Some((style, text)) => Read {
                kind: LineKind::Text,
                text,
                style,
                is_literal: false,
                is_title: true,
            },
            None => plain(false),
        }
    }

    /// Vrai pour chaque ligne d'un bloc de code placé dans une citation, clôtures comprises.
    fn is_quoted_code(&mut self, text: &str) -> bool {
        match self.quoted_fence {
            Some((mark, length)) => {
                if closes(text, mark, length) {
                    self.quoted_fence = None;
                }
                true
            }
            None => {
                let fence = read_fence(text.trim_start(), 0, 0);
                self.quoted_fence = fence.map(|fence| (fence.mark, fence.length));
                self.quoted_fence.is_some()
            }
        }
    }

    fn push_read(&mut self, at: usize, source: &str, read: &Read<'_>, level: u8) {
        let text = read.text;
        let trimmed = text.trim_end();
        // Une seule espace n'est pas une marque : elle reste. Deux font un retour à la ligne.
        let text = if read.is_title {
            without_closing(trimmed)
        } else if text.len() - trimmed.len() < 2 {
            text
        } else {
            trimmed
        };
        // Un texte collé n'a pas besoin de sa place exacte : elle sert à réécrire un fichier.
        let before = source.len() - read.text.len();
        let line = if read.is_literal || text.len() > LONGEST_MARKED {
            Line::styled(text, read.style)
        } else {
            marks::read(text, read.style)
        };
        let after = source.len() - before - text.len();
        let line = linked(line).with(read.kind.clone(), level);
        self.push(at, vec![line], [before, after]);
    }

    fn push(&mut self, at: usize, lines: Vec<Line>, [before, after]: [usize; 2]) {
        self.elements.push(Element {
            lines,
            source: at..at + 1,
            before,
            after,
        });
    }

    fn add_code(&mut self, at: usize, source: &str) {
        let (Some(fence), Some(element)) = (&mut self.fence, self.elements.last_mut()) else {
            return;
        };
        element.source.end = at + 1;
        if closes(source, fence.mark, fence.length) {
            return self.close_fence();
        }
        let text = &source[without_columns(source, fence.indent)..];
        let kind = LineKind::Code(fence.code.clone());
        fence.code.starts_block = false;
        element
            .lines
            .push(Line::plain(text).with(kind, fence.level));
    }

    /// Un bloc vide garde une ligne. Un bloc jamais fermé va jusqu'à la fin.
    fn close_fence(&mut self) {
        if let Some(fence) = self.fence.take()
            && fence.code.starts_block
            && let Some(element) = self.elements.last_mut()
        {
            let line = Line::empty(LineKind::Code(fence.code), fence.level);
            element.lines.push(line);
        }
    }
}

/// RG-423
fn linked(line: Line) -> Line {
    let whole = 0..line.text().len();
    line.with_addresses_linked(&whole).unwrap_or(line)
}

/// La largeur du retrait.
pub fn columns(text: &str) -> usize {
    let spaces = text.bytes().take_while(|byte| matches!(byte, b' ' | b'\t'));
    spaces.fold(0, after_space)
}

fn after_space(column: usize, byte: u8) -> usize {
    if byte == b'\t' {
        (column / COLUMNS_PER_TAB + 1) * COLUMNS_PER_TAB
    } else {
        column + 1
    }
}

/// Où commence le texte, une fois enlevé au plus ce retrait. En octets.
pub fn without_columns(source: &str, wanted: usize) -> usize {
    let mut column = 0;
    let mut at = 0;
    for byte in source.bytes() {
        if column >= wanted || !matches!(byte, b' ' | b'\t') {
            break;
        }
        column = after_space(column, byte);
        at += 1;
    }
    at
}

fn read_fence(content: &str, indent: usize, level: u8) -> Option<Fence> {
    let mark = content.chars().next()?;
    let info = content.trim_start_matches(mark);
    let length = content.len() - info.len();
    let is_fence = matches!(mark, '`' | '~')
        && length >= SHORTEST_FENCE
        && !(mark == '`' && info.contains('`'));
    let info = info.trim();
    is_fence.then(|| Fence {
        mark,
        length,
        indent,
        code: CodeLine {
            language: (!info.is_empty()).then(|| Arc::from(info)),
            starts_block: true,
            ..CodeLine::default()
        },
        level,
    })
}

fn closes(source: &str, mark: char, length: usize) -> bool {
    let source = source.trim();
    source.len() >= length && source.chars().all(|letter| letter == mark)
}

/// `---`, `***` ou `_ _ _`.
fn is_rule(content: &str) -> bool {
    let mut letters = content.chars().filter(|letter| !letter.is_whitespace());
    let Some(first) = letters.next() else {
        return false;
    };
    let mut count = 1;
    matches!(first, '-' | '*' | '_')
        && letters.all(|letter| {
            count += 1;
            letter == first
        })
        && count >= 3
}

/// Un trait n'est pas une puce, un `-` seul non plus.
fn read_item(content: &str) -> Option<(LineKind, &str)> {
    let rest = content.strip_prefix(['-', '*', '+'])?;
    if !rest.starts_with([' ', '\t']) || is_rule(content) {
        return None;
    }
    let text = rest.trim_start();
    for (mark, is_done) in [("[ ]", false), ("[x]", true), ("[X]", true)] {
        if let Some(text) = text.strip_prefix(mark)
            && (text.is_empty() || text.starts_with([' ', '\t']))
        {
            return Some((LineKind::Task { is_done }, text.trim_start()));
        }
    }
    Some((LineKind::Bullet, text))
}

/// Une citation dans une citation n'en fait qu'une.
fn read_quote(content: &str) -> Option<&str> {
    let mut text = content.strip_prefix('>')?;
    loop {
        text = text.strip_prefix(' ').unwrap_or(text);
        match text.strip_prefix('>') {
            Some(rest) => text = rest,
            None => return Some(text),
        }
    }
}

/// RG-518
fn read_title(content: &str) -> Option<(Style, &str)> {
    let text = content.trim_start_matches('#');
    let level = content.len() - text.len();
    let size = *Size::TITLES.get(level.checked_sub(1)?)?;
    if !text.starts_with([' ', '\t']) {
        return None;
    }
    let text = text.trim_start();
    (!without_closing(text.trim_end()).is_empty())
        .then(|| (Formatting::Size(size).put(Style::default()), text))
}

/// `# titre #` : la seconde marque ne compte pas.
fn without_closing(title: &str) -> &str {
    let closed = title.trim_end_matches('#');
    if closed.is_empty() || closed.ends_with([' ', '\t']) {
        closed.trim_end()
    } else {
        title
    }
}
