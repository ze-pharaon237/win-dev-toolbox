//! La lecture du fichier d'une note. Mal écrite à la main, une ligne reste un simple texte (RG-359).

use std::sync::Arc;

use chrono::NaiveDate;

use super::{
    BULLET, DATE, DATE_FORMAT, DETAILS, DETAILS_END, DONE_TASK, ENCRYPTED, FIRST_WITH_DAY_SIZES,
    FIRST_WITH_QUOTES, FormatError, HEADER, HEADER_END, HEIGHT, INDENT, NAME, Note, OPEN, QUOTE,
    REDUCES, SHORTEST_FENCE, SOURCE, SUMMARY, SUMMARY_END, TAB, TASK, VERSION, base, is_escapable,
    tags::{has_unknown_value, is_open, read_tag},
};
use crate::tools::notepad::domain::{
    markdown::source::{Problem, ProblemKind, Source, SourceFormat},
    notes::protection::Protection,
    text::{
        block_height::BlockHeight,
        code_indent::CodeIndent,
        line::{Address, Line},
        line_kind::{Accordion, CodeLine, LineKind},
        links,
        note_text::Lines,
        outline::{self, DEEPEST},
        style::{Size, Style},
    },
};

pub struct Header {
    version: u32,
    pub name: String,
    source: Option<SourceFormat>,
    pub protection: Protection,
}

/// Laisse `lines` au début du texte.
pub fn read_header<'a>(lines: &mut impl Iterator<Item = &'a str>) -> Result<Header, FormatError> {
    let version = lines.next().and_then(|line| line.strip_prefix(HEADER));
    let version: u32 = version
        .and_then(|version| version.trim().parse().ok())
        .ok_or(FormatError::NotANote)?;
    if version > VERSION {
        return Err(FormatError::Newer);
    }
    let mut header = Header {
        version,
        name: String::new(),
        source: None,
        protection: Protection::None,
    };
    loop {
        let line = lines.next().ok_or(FormatError::NotANote)?;
        if line == HEADER_END {
            return Ok(header);
        }
        if let Some(written) = line.strip_prefix(NAME) {
            header.name = written.to_owned();
        } else if let Some(mark) = line.strip_prefix(SOURCE) {
            header.source = SourceFormat::find(mark);
        } else if let Some(mark) = line.strip_prefix(ENCRYPTED) {
            // Un mode inconnu : une appli plus récente l'a écrit.
            header.protection = Protection::find(mark).ok_or(FormatError::Newer)?;
        }
    }
}

/// `lines` : ce qui suit l'en-tête.
pub fn read_body<'a>(header: Header, lines: impl Iterator<Item = &'a str>) -> Note {
    let mut note = Note {
        name: header.name,
        ..Note::default()
    };
    let Some(format) = header.source else {
        (note.lines, _) = Reader::read(lines, header.version >= FIRST_WITH_QUOTES);
        if header.version < FIRST_WITH_DAY_SIZES {
            write_day_sizes(&mut note.lines);
        }
        return note;
    };
    let source = Source::new(format, lines);
    let problem;
    (note.lines, problem) = source.read();
    // Une note a pu être corrigée dans un autre éditeur.
    let is_kept = problem.is_some() || format == SourceFormat::Markdown;
    note.source = is_kept.then_some(source);
    // Un source gardé tel quel reste tel quel.
    if header.version < FIRST_WITH_DAY_SIZES && !is_kept {
        write_day_sizes(&mut note.lines);
    }
    note
}

/// RG-684 : le titre d'un jour garde l'aspect qu'il avait.
fn write_day_sizes(lines: &mut Lines) {
    for line in lines {
        if matches!(line.kind(), LineKind::Accordion(accordion) if accordion.date.is_some()) {
            let sized = line.restyled(0..line.text().len(), |style| Style {
                size: match style.size {
                    Size::Normal => Size::H3,
                    chosen => chosen,
                },
                ..style
            });
            *line = Arc::new(sized);
        }
    }
}

/// Voir `note_format::read_pasted`.
pub fn read_pasted(text: &str) -> Option<Result<Lines, Problem>> {
    let (skipped, version) = match read_header(&mut lines_of(text)) {
        // Illisible ici, ou ce n'est pas le texte d'une note.
        Ok(header) if header.protection.is_encrypted() || header.source.is_some() => return None,
        Ok(header) => {
            let end = lines_of(text).position(|line| line == HEADER_END);
            (end.map_or(0, |end| end + 1), header.version)
        }
        Err(_) if has_accordion(text) => (0, VERSION),
        Err(_) => return None,
    };
    let lines = lines_of(text).skip(skipped);
    let (mut lines, problem) = Reader::read(lines, version >= FIRST_WITH_QUOTES);
    if let Some(Problem { line, kind }) = problem {
        let line = line + skipped;
        return Some(Err(Problem { line, kind }));
    }
    if version < FIRST_WITH_DAY_SIZES {
        write_day_sizes(&mut lines);
    }
    Some(Ok(lines))
}

/// RG-783 : `<details…><summary>` au début d'une ligne. Dans un bloc de code, ce n'est qu'un exemple.
fn has_accordion(text: &str) -> bool {
    let mut fence: Option<&str> = None;
    lines_of(text).map(str::trim).any(|line| {
        if let Some(marks) = fence {
            fence.take_if(|_| line == marks);
            return false;
        }
        fence = read_fence(line).map(|(marks, _)| marks);
        let details = line.strip_prefix(DETAILS);
        let title = details.and_then(|rest| rest.split_once('>'));
        title.is_some_and(|(_, title)| title.starts_with(SUMMARY))
    })
}

pub fn lines_of(text: &str) -> impl Iterator<Item = &str> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    // Un éditeur de Windows a pu changer toutes les fins de ligne.
    let first = text.split('\n').next().unwrap_or_default();
    let is_crlf = first.ends_with('\r');
    text.split_terminator('\n').map(move |line| {
        let without = is_crlf.then(|| line.strip_suffix('\r')).flatten();
        without.unwrap_or(line)
    })
}

struct Fence {
    /// Ce qui le ferme.
    marks: String,
    code: CodeLine,
    level: u8,
    /// La ligne qui l'ouvre.
    line: usize,
}

/// Les lignes déjà lues, et ce qui n'est pas encore fermé.
#[derive(Default)]
pub struct Reader {
    lines: Lines,
    open: Vec<u8>,
    fence: Option<Fence>,
    has_quotes: bool,
    /// La ligne lue, et celle de chaque accordéon ouvert.
    at: usize,
    opened_at: Vec<usize>,
    /// RG-465 : la première erreur.
    problem: Option<Problem>,
}

impl Reader {
    pub fn read<'a>(
        sources: impl Iterator<Item = &'a str>,
        has_quotes: bool,
    ) -> (Lines, Option<Problem>) {
        let mut reader = Self {
            has_quotes,
            ..Self::default()
        };
        for (at, source) in sources.enumerate() {
            reader.at = at;
            reader.add(source);
        }
        let problem = reader.first_problem();
        // Un fichier coupé : son dernier bloc n'est pas fermé.
        reader.close_fence();
        let mut lines = reader.lines;
        if lines.is_empty() {
            lines.push(Arc::default());
        }
        outline::settle(None, &mut lines);
        (lines, problem)
    }

    /// RG-465 : un bloc de code jamais fermé avale la fin des accordéons. Lui seul est alors à corriger.
    fn first_problem(&self) -> Option<Problem> {
        let unclosed = match &self.fence {
            Some(fence) => Some((fence.line, ProblemKind::OpenCode)),
            None => {
                let line = self.opened_at.first();
                line.map(|line| (*line, ProblemKind::OpenAccordion))
            }
        };
        let unclosed = unclosed.map(|(line, kind)| Problem { line, kind });
        let problems = [self.problem, unclosed].into_iter().flatten();
        problems.min_by_key(|problem| problem.line)
    }

    fn report(&mut self, kind: ProblemKind) {
        let line = self.at;
        self.problem.get_or_insert(Problem { line, kind });
    }

    /// Un texte et sa mise en forme.
    fn read_text(&mut self, source: &str) -> Line {
        let (line, problem) = read_line(source);
        if let Some(kind) = problem {
            self.report(kind);
        }
        line
    }

    fn push(&mut self, line: Line) {
        self.lines.push(Arc::new(line));
    }

    fn close_fence(&mut self) {
        // Un bloc écrit à la main peut n'avoir aucune ligne.
        if let Some(fence) = self.fence.take()
            && fence.code.starts_block
        {
            self.push(Line::empty(LineKind::Code(fence.code), fence.level));
        }
    }

    fn add(&mut self, source: &str) {
        if let Some(fence) = &mut self.fence {
            if source.trim_start_matches(' ') == fence.marks {
                return self.close_fence();
            }
            let kind = LineKind::Code(fence.code.clone());
            // Le reste n'est que sur la première ligne.
            fence.code = CodeLine {
                language: fence.code.language.take(),
                indent: fence.code.indent,
                ..CodeLine::default()
            };
            let line = Line::plain(source).with(kind, fence.level);
            return self.push(line);
        }
        if source.trim() == DETAILS_END {
            if self.open.pop().is_some() {
                self.opened_at.pop();
                return;
            }
            self.report(ProblemKind::ExtraAccordionEnd);
        }
        let base = base(&self.open);
        let previous = self.lines.last().map(|line| &**line);
        let deepest = outline::allowed_after(previous).saturating_sub(base);
        let spaces = source.bytes().take_while(|byte| *byte == b' ').count();
        let depth = deepest.min(u8::try_from(spaces / INDENT.len()).unwrap_or(u8::MAX));
        let source = &source[usize::from(depth) * INDENT.len()..];
        let level = (base + depth).min(DEEPEST);

        let accordion = read_accordion(source);
        if let Some(Err(kind)) = accordion {
            self.report(kind);
        }
        if let Some(Ok((accordion, title))) = accordion {
            let title = self.read_text(title);
            self.push(title.with(LineKind::Accordion(accordion), level));
            self.open.push(level);
            self.opened_at.push(self.at);
        } else if let Some((marks, language)) = read_fence(source) {
            self.fence = Some(Fence {
                marks: marks.to_owned(),
                code: read_code_info(language),
                level,
                line: self.at,
            });
        } else {
            let (kind, text) = match source.strip_prefix(QUOTE.trim_end()) {
                // Un éditeur a pu enlever l'espace d'une citation vide.
                Some(rest) if self.has_quotes && (rest.is_empty() || rest.starts_with(' ')) => {
                    (LineKind::Quote, rest.strip_prefix(' ').unwrap_or_default())
                }
                _ => read_kind(source),
            };
            let line = self.read_text(text);
            self.push(line.with(kind, level));
        }
    }
}

/// Le langage, puis les choix de ce bloc. Un choix inconnu fait partie du langage, qui reste tel quel
/// (RG-378).
fn read_code_info(info: &str) -> CodeLine {
    let mut code = CodeLine {
        starts_block: true,
        ..CodeLine::default()
    };
    let (mut language, mut indent) = (info, None);
    loop {
        let (before, last) = language.rsplit_once(' ').unwrap_or(("", language));
        if let Some(found) = last.strip_prefix(TAB).and_then(CodeIndent::find)
            && indent.is_none()
        {
            indent = Some(found);
        } else if let Some(found) = last.strip_prefix(HEIGHT).and_then(BlockHeight::find)
            && code.height.is_none()
        {
            code.height = Some(found);
        } else if last == REDUCES && !code.reduces {
            code.reduces = true;
        } else {
            break;
        }
        language = before;
    }
    code.indent = indent.unwrap_or_default();
    code.language = (!language.is_empty()).then(|| language.into());
    code
}

/// RG-359, RG-465 : mal écrite, la ligne est un simple texte, et l'erreur est rendue. Rien si ce n'est pas un
/// accordéon : `<details-menu>` est une autre balise.
fn read_accordion(source: &str) -> Option<Result<(Accordion, &str), ProblemKind>> {
    let rest = source.strip_prefix(DETAILS)?;
    (rest.is_empty() || rest.starts_with([' ', '>'])).then(|| read_details(rest))
}

/// Ce qui suit `<details`.
fn read_details(rest: &str) -> Result<(Accordion, &str), ProblemKind> {
    let (attributes, title) = rest.split_once('>').ok_or(ProblemKind::NoTitle)?;
    let mut accordion = Accordion {
        is_open: false,
        date: None,
    };
    for attribute in attributes.split_ascii_whitespace() {
        if attribute == OPEN {
            accordion.is_open = true;
        } else {
            let date = attribute.strip_prefix(DATE);
            let date = date.ok_or(ProblemKind::UnknownWord)?;
            let date = NaiveDate::parse_from_str(date, DATE_FORMAT);
            accordion.date = Some(date.map_err(|_| ProblemKind::BadDate)?);
        }
    }
    let title = title
        .strip_prefix(SUMMARY)
        .ok_or(ProblemKind::NoTitle)?
        .strip_suffix(SUMMARY_END)
        .ok_or(ProblemKind::OpenTitle)?;
    Ok((accordion, title))
}

/// Les accents graves qui ouvrent un bloc, et son langage.
fn read_fence(source: &str) -> Option<(&str, &str)> {
    let (marks, language) = source.split_at(source.bytes().take_while(|b| *b == b'`').count());
    (marks.len() >= SHORTEST_FENCE && !language.contains('`')).then_some((marks, language))
}

/// Un éditeur a pu enlever l'espace d'une tâche ou d'une puce vide.
fn read_kind(source: &str) -> (LineKind, &str) {
    for (mark, kind) in [
        (TASK, LineKind::TASK),
        (DONE_TASK, LineKind::Task { is_done: true }),
        (BULLET, LineKind::Bullet),
    ] {
        if let Some(text) = source.strip_prefix(mark) {
            return (kind, text);
        }
        if source == mark.trim_end() {
            return (kind, "");
        }
    }
    (LineKind::Text, source)
}

/// Une ligne en cours de lecture.
#[derive(Default)]
struct ReadLine {
    line: Line,
    /// Ce qui suit le dernier « [ », et la mise en forme de ce crochet : peut-être un lien.
    bracket: Option<(Line, Style)>,
}

impl ReadLine {
    fn push(&mut self, text: &str, style: Style) {
        let line = match &mut self.bracket {
            Some((inside, _)) => inside,
            None => &mut self.line,
        };
        line.push(text, style);
    }

    /// Ce crochet n'ouvrait pas un lien.
    fn drop_bracket(&mut self) {
        if let Some((inside, style)) = self.bracket.take() {
            self.line.push("[", style);
            self.line.append(&inside);
        }
    }

    /// Rend faux s'il n'y a pas de texte à lier.
    fn close_link(&mut self, address: &Address) -> bool {
        let inside = self
            .bracket
            .take_if(|(inside, _)| !inside.text().is_empty());
        if let Some((inside, _)) = &inside {
            let whole = 0..inside.text().len();
            self.line.append(&inside.linked(whole, Some(address)));
        }
        inside.is_some()
    }
}

/// RG-465 : rend aussi la première erreur de la ligne.
fn read_line(source: &str) -> (Line, Option<ProblemKind>) {
    let mut read = ReadLine::default();
    let mut problem = None;
    let mut style = Style::default();
    // Le texte ordinaire est ajouté d'un bloc.
    let mut start = 0;
    let mut at = 0;
    while let Some(found) = source[at..].find(['*', '`', '~', '<', '\\', '[', ']']) {
        at += found;
        let rest = &source[at..];
        let (length, next_style) = if let Some(after) = rest.strip_prefix('\\') {
            if let Some(escaped) = after.chars().next().filter(|next| is_escapable(*next)) {
                read.push(&source[start..at], style);
                start = at + 1;
                at = start + escaped.len_utf8();
            } else {
                at += 1;
            }
            continue;
        } else if rest.starts_with('[') {
            read.push(&source[start..at], style);
            read.drop_bracket();
            read.bracket = Some((Line::default(), style));
            at += 1;
            start = at;
            continue;
        } else if let Some(after) = rest.strip_prefix(']') {
            if let Some((length, address)) = read_address(after) {
                read.push(&source[start..at], style);
                start = at;
                if read.close_link(&address) {
                    at += length;
                    start = at + 1;
                }
            }
            at += 1;
            continue;
        } else if let Some((length, next_style)) = read_mark(rest, style) {
            if rest.starts_with("</") && next_style == style {
                problem.get_or_insert(ProblemKind::ExtraTagEnd);
            }
            (length, next_style)
        } else {
            if has_unknown_value(rest) {
                problem.get_or_insert(ProblemKind::UnknownValue);
            }
            at += 1;
            continue;
        };
        read.push(&source[start..at], style);
        style = next_style;
        at += length;
        start = at;
    }
    read.push(&source[start..], style);
    read.drop_bracket();
    if is_open(style) {
        problem.get_or_insert(ProblemKind::OpenTag);
    }
    (read.line, problem)
}

/// L'adresse entre parenthèses au début de `rest`, et ce qu'elle occupe avec elles. Rien si ce n'est pas
/// une adresse : le texte reste tel quel (RG-359).
fn read_address(rest: &str) -> Option<(usize, Address)> {
    let inside = rest.strip_prefix('(')?;
    let mut address = String::new();
    let mut depth = 0;
    let mut letters = inside.char_indices().peekable();
    while let Some((at, letter)) = letters.next() {
        match letter {
            '\\' => {
                let escaped = letters.next_if(|(_, next)| is_escapable(*next));
                address.push(escaped.map_or('\\', |(_, next)| next));
                continue;
            }
            ')' if depth == 0 => {
                // « ( » et « ) ».
                return links::is_address(&address).then(|| (at + 2, address.into()));
            }
            ')' => depth -= 1,
            '(' => depth += 1,
            letter if letter.is_whitespace() => return None,
            _ => {}
        }
        address.push(letter);
    }
    None
}

/// La longueur de la marque au début de `rest`, et la mise en forme qui la suit.
fn read_mark(rest: &str, mut style: Style) -> Option<(usize, Style)> {
    let length = if rest.starts_with("**") {
        style.bold = !style.bold;
        2
    } else if rest.starts_with('*') {
        style.italic = !style.italic;
        1
    } else if rest.starts_with("~~") {
        style.strike = !style.strike;
        2
    } else if rest.starts_with('`') {
        style.code = !style.code;
        1
    } else {
        return read_tag(rest, style);
    };
    Some((length, style))
}
