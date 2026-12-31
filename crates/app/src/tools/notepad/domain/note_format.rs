//! Le fichier d'une note : du Markdown et quelques balises (RG-359, RG-377, RG-381). Sans egui (RG-19).
//! La lecture et l'écriture sont ici, et seulement ici.
//!
//! Ce qui est placé sous une tâche ou une puce a deux espaces de retrait par niveau. Ce qui est dans un
//! accordéon est entre `<details>` et `</details>`, et son retrait repart de zéro.

use std::{str, sync::Arc};

use chrono::NaiveDate;

use super::{
    code_indent::CodeIndent,
    line::{Address, Line},
    line_kind::{Accordion, CodeLine, LineKind},
    links,
    note_text::Lines,
    outline::{self, DEEPEST},
    protection::Protection,
    source::{Problem, ProblemKind, Source, SourceFormat},
    style::Style,
};
use tags::{color_name, has_unknown_value, highlight_name, is_open, read_tag};

mod encrypted;
mod tags;

#[cfg(test)]
#[path = "note_format_test.rs"]
mod note_format_test;

const HEADER: &str = "ngblays-note: ";
/// RG-381 : la version 1 n'avait pas de citation, et « > » y était un texte (RG-438). La version 2 n'avait
/// que deux titres (RG-521). Une note chiffrée a la sienne (ADR 0053).
const VERSION: u32 = 3;
const FIRST_WITH_QUOTES: u32 = 2;
const NAME: &str = "name: ";
/// RG-469 : seulement quand le texte qui suit est à garder tel quel.
const SOURCE: &str = "source: ";
/// RG-522 : le mode de chiffrement.
const ENCRYPTED: &str = "encrypted: ";
const HEADER_END: &str = "---";
/// Bien plus que la version et le nom.
pub const LONGEST_HEADER: usize = 4096;
/// Les balises des accordéons.
const LINE_TAGS: [&str; 4] = [DETAILS, DETAILS_END, SUMMARY, SUMMARY_END];
const DETAILS: &str = "<details";
const DETAILS_END: &str = "</details>";
const SUMMARY: &str = "<summary>";
const SUMMARY_END: &str = "</summary>";
const OPEN: &str = "open";
const DATE: &str = "date=";
const DATE_FORMAT: &str = "%Y-%m-%d";
const TASK: &str = "- [ ] ";
const DONE_TASK: &str = "- [x] ";
const BULLET: &str = "- ";
const QUOTE: &str = "> ";
const TAB: &str = "tab=";
const INDENT: &str = "  ";
/// Entoure un bloc de code. Plus long si le code en contient déjà un.
const SHORTEST_FENCE: usize = 3;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Note {
    pub name: String,
    pub lines: Lines,
    /// RG-468, RG-469 : ce qui est écrit dans le source, à garder tel quel. Il passe avant `lines`.
    pub source: Option<Source>,
    /// RG-464 : le texte d'où viennent les lignes d'un `.md`, s'il a changé dans le source.
    pub file_text: Option<Arc<str>>,
    /// RG-522
    pub protection: Protection,
}

/// Pourquoi un fichier n'est pas lu. RG-15 : son contenu n'est pas cité.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormatError {
    NotANote,
    /// Écrit par une version plus récente de l'appli.
    Newer,
    /// RG-533 : chiffré par un autre compte ou un autre PC, ou abîmé.
    Undecipherable,
}

/// Le contenu du fichier. RG-525 : `None` si Windows refuse de chiffrer.
pub fn write(note: &Note) -> Option<String> {
    let clear = write_clear(note);
    if note.protection.is_encrypted() {
        encrypted::write(note, clear)
    } else {
        Some(clear)
    }
}

/// RG-524 : pour une note chiffrée, ce texte ne va jamais sur le disque.
fn write_clear(note: &Note) -> String {
    let size: usize = note.lines.iter().map(|line| line.text().len() + 1).sum();
    let mut out = String::with_capacity(size + size / 8);
    write_header(&mut out, VERSION, note);
    if let Some(mark) = note.source.as_ref().and_then(Source::mark) {
        out.push_str(&format!("{SOURCE}{mark}\n"));
    }
    out.push_str(&format!("{HEADER_END}\n"));
    match &note.source {
        Some(source) => {
            out.push_str(&source.text());
            out.push('\n');
        }
        None => write_lines(&mut out, &note.lines),
    }
    out
}

fn write_header(out: &mut String, version: u32, note: &Note) {
    out.push_str(&format!("{HEADER}{version}\n{NAME}{}\n", note.name));
    if let Some(mark) = note.protection.mark() {
        out.push_str(&format!("{ENCRYPTED}{mark}\n"));
    }
}

/// RG-464 : le source de ces lignes, sans l'en-tête du fichier.
pub fn write_source(lines: &Lines) -> String {
    let mut out = String::new();
    write_lines(&mut out, lines);
    // Celui de la dernière ligne.
    out.pop();
    out
}

/// RG-465 : les lignes d'un source, et sa première erreur.
pub fn read_source<'a>(source: impl Iterator<Item = &'a str>) -> (Lines, Option<Problem>) {
    Reader::read(source, true)
}

/// Le nom d'une note et son chiffrement, sans lire son texte. `start` : le début du fichier, au moins `LONGEST_HEADER` octets
/// s'il en a autant.
pub fn read_name(start: &[u8]) -> Result<(String, Protection), FormatError> {
    let text = match str::from_utf8(start) {
        Ok(text) => text,
        // Le dernier caractère est peut-être coupé.
        Err(error) => str::from_utf8(&start[..error.valid_up_to()]).unwrap_or_default(),
    };
    read_header(&mut lines_of(text)).map(|header| (header.name, header.protection))
}

pub fn read(bytes: &[u8]) -> Result<Note, FormatError> {
    let text = str::from_utf8(bytes).map_err(|_| FormatError::NotANote)?;
    let mut lines = lines_of(text);
    let header = read_header(&mut lines)?;
    if header.protection.is_encrypted() {
        return encrypted::read(header, lines);
    }
    Ok(read_body(header, lines))
}

/// `lines` : ce qui suit l'en-tête.
fn read_body<'a>(header: Header, lines: impl Iterator<Item = &'a str>) -> Note {
    let mut note = Note {
        name: header.name,
        ..Note::default()
    };
    let Some(format) = header.source else {
        (note.lines, _) = Reader::read(lines, header.version >= FIRST_WITH_QUOTES);
        return note;
    };
    let source = Source::new(format, lines);
    let problem;
    (note.lines, problem) = source.read();
    // Une note a pu être corrigée dans un autre éditeur.
    let is_kept = problem.is_some() || format == SourceFormat::Markdown;
    note.source = is_kept.then_some(source);
    note
}

fn lines_of(text: &str) -> impl Iterator<Item = &str> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    // Un éditeur de Windows a pu changer toutes les fins de ligne.
    let first = text.split('\n').next().unwrap_or_default();
    let is_crlf = first.ends_with('\r');
    text.split_terminator('\n').map(move |line| {
        let without = is_crlf.then(|| line.strip_suffix('\r')).flatten();
        without.unwrap_or(line)
    })
}

struct Header {
    version: u32,
    name: String,
    source: Option<SourceFormat>,
    protection: Protection,
}

/// Laisse `lines` au début du texte.
fn read_header<'a>(lines: &mut impl Iterator<Item = &'a str>) -> Result<Header, FormatError> {
    let version = lines.next().and_then(|line| line.strip_prefix(HEADER));
    let version: u32 = version
        .and_then(|version| version.trim().parse().ok())
        .ok_or(FormatError::NotANote)?;
    if version > encrypted::VERSION {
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

// --- Écrire ---

fn write_lines(out: &mut String, lines: &Lines) {
    // Le niveau des accordéons pas encore fermés.
    let mut open: Vec<u8> = Vec::new();
    let mut fence = String::new();
    for (at, line) in lines.iter().enumerate() {
        while open.last().is_some_and(|level| *level >= line.level()) {
            close_accordion(out, &mut open);
        }
        let indent = INDENT.repeat(usize::from(line.level() - base(&open)));
        match line.kind() {
            LineKind::Code(code) => {
                let end = outline::block_end(lines, at);
                if outline::starts_block(lines, at) {
                    fence = format!("{indent}{}", fence_of(&lines[at..end]));
                    out.push_str(&fence);
                    write_code_info(out, code);
                    out.push('\n');
                }
                // Tel quel, sans retrait ni échappement.
                out.push_str(line.text());
                out.push('\n');
                if end == at + 1 {
                    out.push_str(&fence);
                    out.push('\n');
                }
                continue;
            }
            LineKind::Accordion(accordion) => {
                out.push_str(&indent);
                out.push_str(DETAILS);
                if accordion.is_open {
                    out.push(' ');
                    out.push_str(OPEN);
                }
                if let Some(date) = accordion.date {
                    out.push_str(&format!(" {DATE}{}", date.format(DATE_FORMAT)));
                }
                out.push('>');
                out.push_str(SUMMARY);
                write_text(out, line);
                out.push_str(SUMMARY_END);
                open.push(line.level());
            }
            kind => {
                out.push_str(&indent);
                out.push_str(match kind {
                    LineKind::Task { is_done: false } => TASK,
                    LineKind::Task { is_done: true } => DONE_TASK,
                    LineKind::Bullet => BULLET,
                    LineKind::Quote => QUOTE,
                    _ => "",
                });
                write_text(out, line);
            }
        }
        out.push('\n');
    }
    while !open.is_empty() {
        close_accordion(out, &mut open);
    }
}

/// Le niveau qui n'a pas de retrait.
fn base(open: &[u8]) -> u8 {
    open.last().map_or(0, |level| level + 1)
}

fn close_accordion(out: &mut String, open: &mut Vec<u8>) {
    if let Some(level) = open.pop() {
        out.push_str(&INDENT.repeat(usize::from(level - base(open))));
        out.push_str(DETAILS_END);
        out.push('\n');
    }
}

/// Un accent grave de plus que le plus long début de ligne du code, comme en Markdown.
/// Le langage, puis le retrait s'il n'est pas celui de départ (RG-441).
fn write_code_info(out: &mut String, code: &CodeLine) {
    let language = code.language.as_deref().unwrap_or_default();
    out.push_str(language);
    if code.indent != CodeIndent::default() {
        if !language.is_empty() {
            out.push(' ');
        }
        out.push_str(TAB);
        out.push_str(code.indent.written());
    }
}

/// Un retrait inconnu fait partie du langage, qui reste tel quel (RG-378).
fn read_code_info(info: &str) -> CodeLine {
    let (language, last) = info.rsplit_once(' ').unwrap_or(("", info));
    let indent = last.strip_prefix(TAB).and_then(CodeIndent::find);
    let language = if indent.is_some() { language } else { info };
    CodeLine {
        language: (!language.is_empty()).then(|| language.into()),
        indent: indent.unwrap_or_default(),
        starts_block: true,
        is_expanded: false,
    }
}

pub(super) fn fence_of(block: &[Arc<Line>]) -> String {
    let marks = block.iter().map(|line| fence_length(line.text()) + 1);
    let length = marks.max().unwrap_or_default().max(SHORTEST_FENCE);
    "`".repeat(length)
}

fn fence_length(line: &str) -> usize {
    let line = line.trim_start().bytes();
    line.take_while(|byte| *byte == b'`').count()
}

/// Sinon, une puce serait relue comme une tâche.
fn looks_like_task(bullet: &str) -> bool {
    [TASK, DONE_TASK].iter().any(|task| {
        let rest = bullet.strip_prefix(task[BULLET.len()..].trim_end());
        rest.is_some_and(|rest| rest.is_empty() || rest.starts_with(' '))
    })
}

fn write_text(out: &mut String, line: &Line) {
    let hides_task = *line.kind() == LineKind::Bullet && looks_like_task(line.text());
    let mut style = Style::default();
    // Le lien ouvert, et la mise en forme de son premier caractère.
    let mut open: Option<(&Address, Style)> = None;
    for next in line.parts() {
        let changes_link = open.map(|(link, _)| link) != next.link;
        if changes_link && let Some(link) = open.take() {
            style = close_link(out, link, style);
        }
        write_change(out, style, next.style);
        style = next.style;
        if changes_link && let Some(link) = next.link {
            out.push('[');
            open = Some((link, style));
        }
        let start = next.range.start;
        let is_line_start = start == 0;
        let part = &line.text()[next.range];
        // Ce qui est déjà recopié de ce morceau.
        let mut copied = 0;
        for (at, letter) in part.char_indices() {
            // La plupart des caractères n'ont jamais de sens dans le format.
            if letter.is_ascii_punctuation() || letter == ' ' {
                let rest = &part[at..];
                let is_first = is_line_start && at == 0;
                // Dans un lien, un crochet le fermerait trop tôt.
                let is_bracket = next.link.is_some() && matches!(letter, '[' | ']');
                // RG-439 : pour un autre lecteur, ce serait du gras ou de l'italique.
                let is_mark =
                    letter == '_' && !next.style.code && is_beside_word(line.text(), start + at);
                let is_mark = is_mark || must_escape(letter, rest, is_first);
                if is_bracket || is_mark || (is_first && hides_task) {
                    out.push_str(&part[copied..at]);
                    out.push('\\');
                    copied = at;
                }
            }
        }
        out.push_str(&part[copied..]);
    }
    if let Some(link) = open {
        style = close_link(out, link, style);
    }
    write_change(out, style, Style::default());
}

/// Ce qui a changé dans le lien se referme avant lui, comme en Markdown. Rend la mise en forme qui suit.
fn close_link(out: &mut String, (address, opened): (&Address, Style), style: Style) -> Style {
    write_change(out, style, opened);
    out.push_str("](");
    for letter in address.chars() {
        if matches!(letter, '(' | ')' | '\\') {
            out.push('\\');
        }
        out.push(letter);
    }
    out.push(')');
    opened
}

/// Faux pour le `_` de `un_nom`, qui n'est jamais une marque.
fn is_beside_word(text: &str, at: usize) -> bool {
    let is_word = |near: Option<char>| near.is_some_and(char::is_alphanumeric);
    !(is_word(text[..at].chars().next_back()) && is_word(text[at + 1..].chars().next()))
}

/// Un `\` n'est ajouté que si le caractère serait mal relu. `rest` commence par lui et s'arrête avec sa
/// mise en forme : une marque, ou la fin de la ligne, vient ensuite.
fn must_escape(letter: char, rest: &str, starts_line: bool) -> bool {
    let next = rest[letter.len_utf8()..].chars().next();
    match letter {
        '*' | '`' => true,
        '~' => next.is_none_or(|next| next == '~'),
        '<' => starts_known_tag(rest),
        ']' => next == Some('('),
        '\\' => next.is_none_or(is_escapable),
        ' ' => starts_line,
        '-' | '>' => starts_line && next.is_none_or(|next| next == ' '),
        _ => false,
    }
}

fn is_escapable(letter: char) -> bool {
    letter.is_ascii_punctuation() || letter == ' '
}

/// RG-359 : une balise inconnue n'en est pas une, et reste telle quelle dans le fichier. Sauf si le source
/// la prendrait pour une erreur (RG-465).
fn starts_known_tag(rest: &str) -> bool {
    LINE_TAGS.iter().any(|tag| rest.starts_with(tag))
        || read_tag(rest, Style::default()).is_some()
        || has_unknown_value(rest)
}

fn write_change(out: &mut String, from: Style, to: Style) {
    let mut tag = |is_changed: bool, letter: char, name: Option<&str>| {
        if is_changed {
            out.push_str(&match name {
                Some(name) => format!("<{letter}:{name}>"),
                None => format!("</{letter}>"),
            });
        }
    };
    tag(from.color != to.color, 'c', to.color.map(color_name));
    let highlight = to.highlight.map(highlight_name);
    tag(from.highlight != to.highlight, 'm', highlight);
    tag(from.size != to.size, 's', to.size.written_name());
    if from.underline != to.underline {
        out.push_str(if to.underline { "<u>" } else { "</u>" });
    }
    for (is_changed, mark) in [
        (from.strike != to.strike, "~~"),
        (from.code != to.code, "`"),
        (from.bold != to.bold, "**"),
        (from.italic != to.italic, "*"),
    ] {
        if is_changed {
            out.push_str(mark);
        }
    }
}

// --- Lire ---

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
struct Reader {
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
    fn read<'a>(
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
            fence.code.starts_block = false;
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
