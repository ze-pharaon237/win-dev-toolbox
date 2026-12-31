//! La mise en forme d'une ligne en Markdown, et ce qu'il faut y protéger (RG-377, RG-428).

use std::ops::Range;

use crate::tools::notepad::domain::{
    markdown,
    text::{
        line::{Address, Line},
        style::Style,
    },
};

/// Garde un retrait, ou un élément vide, que le Markdown effacerait.
pub(super) const FIXED_SPACE: char = '\u{a0}';
const SPACES_PER_TAB: usize = 4;

/// Des caractères voisins de même mise en forme. Le Markdown n'a rien pour les couleurs et les
/// tailles.
#[derive(Clone, PartialEq, Eq)]
struct Chunk {
    range: Range<usize>,
    marks: Marks,
    link: Option<LinkTo>,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "une marque par mise en forme"
)]
struct Marks {
    bold: bool,
    italic: bool,
    /// RG-439
    underline: bool,
    strike: bool,
    /// Toujours à l'intérieur des autres : rien n'y est mis en forme.
    code: bool,
}

#[derive(Clone, PartialEq, Eq)]
enum LinkTo {
    Put(Address),
    /// Une adresse écrite telle quelle.
    Written(Range<usize>),
}

impl Marks {
    fn both(self, other: Self) -> Self {
        Self {
            bold: self.bold && other.bold,
            italic: self.italic && other.italic,
            underline: self.underline && other.underline,
            strike: self.strike && other.strike,
            code: self.code && other.code,
        }
    }

    fn has(self, mark: &str) -> bool {
        match mark {
            "**" => self.bold,
            "*" => self.italic,
            UNDERLINE => self.underline,
            _ => self.strike,
        }
    }
}

const UNDERLINE: &str = markdown::UNDERLINE[0];
/// La balise à l'extérieur : une marque contre un `>` ne se refermerait pas toujours.
const EMPHASIS: [&str; 4] = [UNDERLINE, "**", "*", "~~"];

/// Comment écrire ce qui n'est pas une marque.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Writing {
    /// RG-377 : pour n'importe quel lecteur. Ce qui a un sens en Markdown est protégé.
    Protected,
    /// RG-445 : dans un fichier Markdown modifié sur place, tel que je l'ai tapé.
    AsTyped,
}

/// `is_bold` : toute la ligne est en gras.
pub(super) fn write_line(out: &mut String, line: &Line, is_bold: bool) {
    let text = line.text().trim_end();
    let content = text.trim_start();
    // Quatre espaces feraient un bloc de code, et moins disparaîtraient.
    let start = text.len() - content.len();
    for letter in text[..start].chars() {
        let count = if letter == '\t' { SPACES_PER_TAB } else { 1 };
        out.extend(std::iter::repeat_n(FIXED_SPACE, count));
    }
    write_marks(out, line, start, is_bold, Writing::Protected);
}

/// La ligne à partir de `start`, sans les espaces de la fin.
pub(super) fn write_marks(
    out: &mut String,
    line: &Line,
    start: usize,
    is_bold: bool,
    writing: Writing,
) {
    let text = line.text().trim_end();
    let mut chunks = chunks(line, start..text.len(), is_bold);
    if writing == Writing::AsTyped {
        for chunk in &mut chunks {
            chunk.link.take_if(|link| match link {
                LinkTo::Put(address) => text[chunk.range.clone()] == **address,
                LinkTo::Written(_) => true,
            });
        }
    }
    let mut open: Vec<&str> = Vec::new();
    let mut at = 0;
    while at < chunks.len() {
        let link = &chunks[at].link;
        let count = chunks[at..].iter().take_while(|next| next.link == *link);
        let end = at + count.count();
        let linked = &chunks[at..end];
        let next_is_link = chunks.get(end).is_some_and(|next| next.link.is_some());
        let is_start = at == 0;
        if let Some(link) = link {
            close(out, &mut open, Marks::default());
            let address = match link {
                LinkTo::Put(address) => address,
                LinkTo::Written(range) => &text[range.clone()],
            };
            if let [only] = linked
                && !only.marks.code
                && text[only.range.clone()] == *address
                && !address.contains('&')
            {
                open_marks(out, &mut open, linked);
                out.push('<');
                out.push_str(&text[only.range.clone()]);
                out.push('>');
                close(out, &mut open, Marks::default());
            } else {
                out.push('[');
                write_chunks(out, &mut open, text, linked, [is_start, false], writing);
                close(out, &mut open, Marks::default());
                out.push_str("](");
                for letter in address.chars() {
                    if matches!(letter, '(' | ')' | '\\' | '&') {
                        out.push('\\');
                    }
                    out.push(letter);
                }
                out.push(')');
            }
        } else {
            write_chunks(
                out,
                &mut open,
                text,
                linked,
                [is_start, next_is_link],
                writing,
            );
            close(out, &mut open, Marks::default());
        }
        at = end;
    }
}

/// Une marque ne touche jamais une espace à l'intérieur : le Markdown ne la reconnaîtrait pas.
fn chunks(line: &Line, wanted: Range<usize>, is_bold: bool) -> Vec<Chunk> {
    let text = line.text();
    let addresses = line.addresses(&wanted);
    let mut pieces: Vec<Chunk> = Vec::new();
    for part in line.parts_in(wanted) {
        let marks = marks_of(part.style, is_bold);
        let mut ends: Vec<usize> = Vec::new();
        for address in &addresses {
            let bounds = [address.start, address.end].into_iter();
            ends.extend(bounds.filter(|at| part.range.start < *at && *at < part.range.end));
        }
        ends.push(part.range.end);
        let mut start = part.range.start;
        for end in ends {
            let link = part.link.cloned().map(LinkTo::Put).or_else(|| {
                let mut addresses = addresses.iter();
                let address = addresses.find(|address| address.contains(&start));
                address.cloned().map(LinkTo::Written)
            });
            split_spaces(&mut pieces, text, start..end, marks, link.as_ref());
            start = end;
        }
    }
    // Une espace garde une marque seulement si elle continue des deux côtés.
    let is_space = |chunk: &Chunk| text[chunk.range.clone()].trim().is_empty();
    let mut before = Marks::default();
    for at in 0..pieces.len() {
        if !is_space(&pieces[at]) {
            before = pieces[at].marks;
            continue;
        }
        let next = pieces[at..].iter().find(|next| !is_space(next));
        let next = next.map_or(Marks::default(), |next| next.marks);
        pieces[at].marks = pieces[at].marks.both(before).both(next);
        before = pieces[at].marks;
    }
    let mut chunks: Vec<Chunk> = Vec::new();
    for piece in pieces {
        match chunks.last_mut() {
            Some(last) if last.marks == piece.marks && last.link == piece.link => {
                last.range.end = piece.range.end;
            }
            _ => chunks.push(piece),
        }
    }
    chunks
}

fn marks_of(style: Style, is_bold: bool) -> Marks {
    Marks {
        bold: style.bold || is_bold,
        italic: style.italic,
        underline: style.underline,
        strike: style.strike,
        code: style.code,
    }
}

fn split_spaces(
    pieces: &mut Vec<Chunk>,
    text: &str,
    range: Range<usize>,
    marks: Marks,
    link: Option<&LinkTo>,
) {
    let part = &text[range.clone()];
    let first = range.start + part.len() - part.trim_start().len();
    let last = (range.start + part.trim_end().len()).max(first);
    for range in [range.start..first, first..last, last..range.end] {
        if !range.is_empty() {
            pieces.push(Chunk {
                range,
                marks,
                link: link.cloned(),
            });
        }
    }
}

fn write_chunks(
    out: &mut String,
    open: &mut Vec<&'static str>,
    text: &str,
    chunks: &[Chunk],
    [is_start, next_is_link]: [bool; 2],
    writing: Writing,
) {
    for (at, chunk) in chunks.iter().enumerate() {
        close(out, open, chunk.marks);
        open_marks(out, open, &chunks[at..]);
        let part = &text[chunk.range.clone()];
        if chunk.marks.code {
            write_code_span(out, part);
        } else if writing == Writing::AsTyped {
            out.push_str(part);
        } else {
            let is_last = at + 1 == chunks.len();
            escape(out, part, is_start && at == 0, is_last && next_is_link);
        }
    }
}

/// Ferme ce qui s'arrête ici, et ce qui a été ouvert après.
fn close(out: &mut String, open: &mut Vec<&str>, marks: Marks) {
    let kept = open.iter().take_while(|mark| marks.has(mark)).count();
    for mark in open.drain(kept..).rev() {
        out.push_str(match mark {
            UNDERLINE => markdown::UNDERLINE[1],
            _ => mark,
        });
    }
}

/// La marque qui dure le plus longtemps est ouverte en premier : elle contient les autres.
fn open_marks(out: &mut String, open: &mut Vec<&'static str>, chunks: &[Chunk]) {
    let mut new: Vec<&str> = EMPHASIS.into_iter().collect();
    new.retain(|mark| chunks[0].marks.has(mark) && !open.contains(mark));
    new.sort_by_key(|mark| {
        let lasting = chunks.iter().take_while(|next| next.marks.has(mark));
        std::cmp::Reverse(lasting.count())
    });
    for mark in new {
        out.push_str(mark);
        open.push(mark);
    }
}

fn write_code_span(out: &mut String, code: &str) {
    let mut longest = 0;
    let mut length = 0;
    for letter in code.chars() {
        length = if letter == '`' { length + 1 } else { 0 };
        longest = longest.max(length);
    }
    let fence = "`".repeat(longest + 1);
    let space = if code.starts_with('`') || code.ends_with('`') {
        " "
    } else {
        ""
    };
    out.extend([&fence, space, code, space, &fence]);
}

/// RG-377 : ce qui a un sens en Markdown reste du texte.
fn escape(out: &mut String, text: &str, is_start: bool, next_is_link: bool) {
    let start = if is_start { line_start(text) } else { None };
    let mut before = None;
    for (at, letter) in text.char_indices() {
        let rest = &text[at + letter.len_utf8()..];
        let next = rest.chars().next();
        let is_in_word = |near: Option<char>| near.is_some_and(char::is_alphanumeric);
        let is_escaped = match letter {
            // `$` : une formule, dans GitHub et VS Code.
            '\\' | '`' | '*' | '~' | '[' | ']' | '<' | '$' => true,
            '_' => !(is_in_word(before) && is_in_word(next)),
            '&' => is_entity(rest),
            // Une image.
            '!' => next == Some('[') || (next.is_none() && next_is_link),
            _ => start == Some(at),
        };
        if is_escaped {
            out.push('\\');
        }
        out.push(letter);
        before = Some(letter);
    }
}

/// `&amp;` ou `&#233;`, sans le `&`.
fn is_entity(rest: &str) -> bool {
    let end = rest.find(|letter: char| !letter.is_ascii_alphanumeric() && letter != '#');
    end.is_some_and(|end| end > 0 && rest[end..].starts_with(';'))
}

/// Le caractère qui ferait de cette ligne un titre, une liste, une citation, un trait ou un tableau.
fn line_start(text: &str) -> Option<usize> {
    let first = text.chars().next()?;
    let ends = |rest: &str| rest.chars().next().is_none_or(char::is_whitespace);
    let is_only = |allowed: &str| text.chars().all(|letter| allowed.contains(letter));
    let is_mark = match first {
        '>' => true,
        '#' => ends(text.trim_start_matches('#')),
        '-' | '+' => ends(&text[1..]) || is_only("-:| \t"),
        '=' => is_only("= \t"),
        ':' | '|' => is_only("-:| \t"),
        _ => false,
    };
    if is_mark {
        return Some(0);
    }
    let digits = text.bytes().take_while(u8::is_ascii_digit).count();
    let rest = text[digits..].strip_prefix(['.', ')']);
    (digits > 0 && rest.is_some_and(ends)).then_some(digits)
}
