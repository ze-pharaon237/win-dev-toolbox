//! Réécrire un `.md` (RG-445) : une ligne inchangée reprend son texte d'origine, une ligne modifiée garde
//! sa marque. Sans egui (RG-19).

use std::{
    collections::{HashMap, VecDeque},
    ops::Range,
    sync::Arc,
};

use super::Written;
use crate::tools::notepad::domain::{
    export,
    line::Line,
    line_kind::LineKind,
    markdown_reader::{self, Element, columns, without_columns},
    note_format, outline,
    style::{Formatting, Size},
};

/// Rend les lignes du nouveau fichier.
pub fn write(original: &str, lines: &[Arc<Line>]) -> Vec<Written> {
    let sources: Vec<&str> = original.split('\n').collect();
    let elements = markdown_reader::read(original);
    let segments = segments(lines);
    let matched = Matched::new(&elements, lines, &segments);
    let mut writer = Writer {
        sources,
        open: Vec::new(),
        out: Vec::with_capacity(lines.len()),
    };
    for (at, segment) in segments.iter().enumerate() {
        let lines = &lines[segment.clone()];
        match matched.same[at] {
            Some(element) => writer.keep(&elements[element], lines),
            None => {
                let old = matched.changed(at, &elements, lines);
                writer.write(lines, old);
            }
        }
    }
    writer.out
}

/// Une ligne, ou un bloc de code entier. Une puce vide et le bloc de code juste dessous peuvent venir de la
/// même ligne du fichier : ils sont ensemble.
fn segments(lines: &[Arc<Line>]) -> Vec<Range<usize>> {
    let mut segments = Vec::new();
    let mut at = 0;
    while at < lines.len() {
        let code = if is_empty_item(&lines[at]) {
            at + 1
        } else {
            at
        };
        let is_code = lines.get(code).is_some_and(|line| line.kind().is_code());
        let end = if is_code && (code == at || lines[code].level() > lines[at].level()) {
            outline::block_end(lines, code)
        } else {
            at + 1
        };
        segments.push(at..end);
        at = end;
    }
    segments
}

fn is_empty_item(line: &Line) -> bool {
    line.text().is_empty() && matches!(line.kind(), LineKind::Bullet | LineKind::Task { .. })
}

/// Le même type, sans ce que le fichier ne contient pas : la tabulation du bloc, ou s'il est ouvert.
fn same_kind(old: &LineKind, new: &LineKind) -> bool {
    match (old, new) {
        (LineKind::Code(old), LineKind::Code(new)) => old.language == new.language,
        _ => old == new,
    }
}

fn same_content(old: &Line, new: &Line) -> bool {
    old.text() == new.text() && old.parts().eq(new.parts())
}

fn is_same(element: &Element, lines: &[Arc<Line>]) -> bool {
    element.lines.len() == lines.len()
        && element.lines.iter().zip(lines).all(|(old, new)| {
            old.level() == new.level()
                && same_kind(old.kind(), new.kind())
                && same_content(old, new)
        })
}

/// À quel élément d'origine correspond chaque morceau de la note.
struct Matched {
    same: Vec<Option<usize>>,
    is_used: Vec<bool>,
}

impl Matched {
    fn new(elements: &[Element], lines: &[Arc<Line>], segments: &[Range<usize>]) -> Self {
        let mut matched = Self {
            same: vec![None; segments.len()],
            is_used: vec![false; elements.len()],
        };
        let is_same = |element: usize, segment: usize| {
            is_same(&elements[element], &lines[segments[segment].clone()])
        };
        let most = elements.len().min(segments.len());
        let start = (0..most).take_while(|at| is_same(*at, *at)).count();
        let ends = 1..=most - start;
        let ends = ends.take_while(|end| is_same(elements.len() - end, segments.len() - end));
        let end = ends.count();
        for at in 0..start {
            matched.put(at, at);
        }
        for end in 1..=end {
            matched.put(segments.len() - end, elements.len() - end);
        }
        // Au milieu, une ligne a pu changer de place : son texte la retrouve.
        let mut places: HashMap<&str, VecDeque<usize>> = HashMap::new();
        let moved = elements.iter().enumerate();
        for (at, element) in moved.take(elements.len() - end).skip(start) {
            let text = element.lines[0].text();
            places.entry(text).or_default().push_back(at);
        }
        for segment in start..segments.len() - end {
            let text = lines[segments[segment].start].text();
            // Une ligne vide n'a rien à garder, et il y en a trop.
            if text.is_empty() && segments[segment].len() == 1 {
                continue;
            }
            let Some(places) = places.get_mut(text) else {
                continue;
            };
            // La première place libre, si elle est la bonne.
            if let Some(place) = places.iter().position(|at| is_same(*at, segment))
                && let Some(element) = places.remove(place)
            {
                matched.put(segment, element);
            }
        }
        matched
    }

    fn put(&mut self, segment: usize, element: usize) {
        self.same[segment] = Some(element);
        self.is_used[element] = true;
    }

    /// L'élément que ces lignes remplacent : celui qui suivait le morceau d'avant, ou précédait celui d'après.
    fn changed<'a>(
        &self,
        segment: usize,
        elements: &'a [Element],
        lines: &[Arc<Line>],
    ) -> Option<&'a Element> {
        let above = match segment.checked_sub(1) {
            None => Some(0),
            Some(above) => self.same[above].map(|element| element + 1),
        };
        let below = self.same.get(segment + 1).copied().flatten();
        let below = below.and_then(|element| element.checked_sub(1));
        let mut found = [above, below].into_iter().flatten();
        let found = found.find(|at| {
            let is_free = self.is_used.get(*at) == Some(&false);
            is_free && has_same_mark(elements[*at].lines[0].kind(), lines[0].kind())
        });
        found.map(|at| &elements[at])
    }
}

fn has_same_mark(old: &LineKind, new: &LineKind) -> bool {
    std::mem::discriminant(old) == std::mem::discriminant(new)
}

struct Writer<'a> {
    sources: Vec<&'a str>,
    /// Où commence le texte de chaque puce ouverte, en colonnes.
    open: Vec<usize>,
    out: Vec<Written>,
}

impl Writer<'_> {
    /// Tel quel. Seul le retrait change, si ce qui l'entoure n'est plus pareil.
    fn keep(&mut self, element: &Element, lines: &[Arc<Line>]) {
        let first = self.sources[element.source.start];
        if first.trim().is_empty() {
            return self.push(first.to_owned(), Some(element.source.start));
        }
        let level = usize::from(lines[0].level());
        let old = columns(first);
        let new = self.indent(level, Some(old));
        let is_placed = new == old;
        for source in element.source.clone() {
            let text = self.sources[source];
            let text = if is_placed || text.trim().is_empty() {
                text.to_owned()
            } else {
                let kept = &text[without_columns(text, old)..];
                format!("{}{kept}", " ".repeat(new))
            };
            self.push(text, Some(source));
        }
        self.follow(lines, &first[..element.before], new);
    }

    /// Des lignes nouvelles ou modifiées. `old` : ce qu'elles remplacent, pour garder sa marque.
    fn write(&mut self, lines: &[Arc<Line>], old: Option<&Element>) {
        let line = &lines[0];
        if line.kind().is_code() {
            return self.write_code(lines, old);
        }
        let is_blank = *line.kind() == LineKind::Text && line.text().trim().is_empty();
        if is_blank {
            return self.push(line.text().to_owned(), None);
        }
        let level = usize::from(line.level());
        let source = old.map(|old| old.source.start);
        let first = source.map(|source| self.sources[source]);
        let base = self.indent(level, first.map(columns));
        let old = old.zip(first).map(|(old, first)| Old {
            line: &old.lines[0],
            mark: first[..old.before].trim_start(),
            // Sous une puce vide, c'est le début d'un bloc de code.
            content: match old.lines.len() {
                1 => &first[old.before..first.len() - old.after],
                _ => "",
            },
            after: &first[first.len() - old.after..],
        });
        let (mark, content) = marked(line, old.as_ref());
        let after = old.map_or("", |old| old.after);
        let mark = format!("{}{mark}", " ".repeat(base));
        self.push(format!("{mark}{content}{after}"), source);
        self.follow(&lines[..1], &mark, base);
        if lines.len() > 1 {
            // Le bloc de code d'une puce vide.
            self.write_code(&lines[1..], None);
        }
    }

    fn write_code(&mut self, lines: &[Arc<Line>], old: Option<&Element>) {
        let LineKind::Code(code) = lines[0].kind() else {
            return;
        };
        let level = usize::from(lines[0].level());
        let old_indent = old.map(|old| columns(self.sources[old.source.start]));
        let indent = " ".repeat(self.indent(level, old_indent));
        let language = code.language.as_deref().unwrap_or_default();
        let mut fence = note_format::fence_of(lines);
        let mut opening = format!("{fence}{language}");
        if let Some(old) = old
            && let LineKind::Code(old_code) = old.lines[0].kind()
        {
            let first = self.sources[old.source.start].trim();
            let mark = first.chars().next().unwrap_or('`');
            let length = first.len() - first.trim_start_matches(mark).len();
            // Les mêmes marques, si le nouveau code n'en contient pas autant.
            let marks = mark.to_string().repeat(length);
            if !lines
                .iter()
                .any(|line| line.text().trim_start().starts_with(&marks))
            {
                opening = if old_code.language == code.language {
                    first.to_owned()
                } else {
                    format!("{marks}{language}")
                };
                fence = marks;
            }
        }
        self.push(format!("{indent}{opening}"), None);
        for line in lines {
            let text = line.text();
            let indent = if text.is_empty() { "" } else { &indent };
            self.push(format!("{indent}{text}"), None);
        }
        self.push(format!("{indent}{fence}"), None);
        self.open.truncate(level);
    }

    fn push(&mut self, text: String, source: Option<usize>) {
        self.out.push(Written { text, source });
    }

    /// Le retrait d'une ligne de ce niveau, en colonnes : l'ancien, s'il la met toujours au même niveau.
    fn indent(&self, level: usize, old: Option<usize>) -> usize {
        let above = level.min(self.open.len()).checked_sub(1);
        let base = above.map_or(0, |above| self.open[above]);
        let is_placed =
            |old: &usize| base <= *old && self.open.get(level).is_none_or(|next| *old < *next);
        old.filter(is_placed).unwrap_or(base)
    }

    /// Retient où finit la marque de cette puce, pour ce qui est dessous.
    fn follow(&mut self, lines: &[Arc<Line>], mark: &str, indent: usize) {
        self.open.truncate(usize::from(lines[0].level()));
        if lines[0].kind().is_container() {
            self.open.push(indent + item_width(mark.trim_start()));
        }
    }
}

/// La place que prend la marque d'une puce. Celle d'une tâche ne compte pas sa case.
fn item_width(mark: &str) -> usize {
    let spaces = columns(mark.get(1..).unwrap_or_default());
    1 + if (1..=4).contains(&spaces) { spaces } else { 1 }
}

/// La ligne d'origine de celle qui a changé.
struct Old<'a> {
    line: &'a Line,
    mark: &'a str,
    content: &'a str,
    after: &'a str,
}

/// La marque d'une ligne et son texte.
fn marked(line: &Line, old: Option<&Old<'_>>) -> (String, String) {
    let mark = old.map(|old| old.mark).filter(|mark| !mark.is_empty());
    let mark = match line.kind() {
        LineKind::Task { is_done } => {
            let new = if *is_done { "[x]" } else { "[ ]" };
            let mark = mark.map(|mark| {
                let start = mark.find('[').unwrap_or_default();
                let end = mark.find(']').map_or(start, |end| end + 1);
                format!("{}{new}{}", &mark[..start], &mark[end..])
            });
            mark.unwrap_or_else(|| format!("- {new} "))
        }
        LineKind::Bullet => mark.unwrap_or("- ").to_owned(),
        LineKind::Quote => mark.unwrap_or("> ").to_owned(),
        LineKind::Text | LineKind::Accordion(_) | LineKind::Code(_) => {
            return titled(line, old);
        }
    };
    // `- [ ]` sans rien derrière.
    let is_apart = mark.ends_with([' ', '\t']) || line.text().is_empty();
    let mark = if is_apart { mark } else { mark + " " };
    (mark, content(line, old))
}

/// Un titre ou un texte.
fn titled(line: &Line, old: Option<&Old<'_>>) -> (String, String) {
    let mut sizes = line.parts().map(|part| part.style.size);
    let mark = match sizes.next() {
        Some(Size::Title) => "# ",
        Some(Size::Large) => "## ",
        _ => "",
    };
    let old_mark = old.map_or("", |old| old.mark);
    let depth = old_mark.bytes().take_while(|byte| *byte == b'#').count();
    let is_bold = line.parts().all(|part| part.style.bold);
    let (mark, removed) = if depth > 2 && mark.is_empty() && is_bold {
        // `###` : une ligne en gras.
        (old_mark, Some(Formatting::Bold))
    } else if depth > 0 && depth + 1 == mark.len() {
        (old_mark, None)
    } else {
        (mark, None)
    };
    if let Some(old) = old
        && mark == old_mark
        && same_content(old.line, line)
    {
        return (mark.to_owned(), old.content.to_owned());
    }
    let whole = 0..line.text().len();
    let line = line.restyled(whole, |style| {
        let style = Formatting::Size(Size::Normal).put(style);
        removed.map_or(style, |removed| removed.remove(style))
    });
    (mark.to_owned(), content(&line, old))
}

/// Ce que j'ai tapé, tel quel : dans un fichier Markdown, un `*` est un `*`. Sauf si la ligne en protégeait
/// déjà, avec des `\`.
fn content(line: &Line, old: Option<&Old<'_>>) -> String {
    if let Some(old) = old.filter(|old| same_content(old.line, line)) {
        return old.content.to_owned();
    }
    let protects = old.is_some_and(|old| old.content.contains('\\'));
    export::marked_line(line, protects)
}
