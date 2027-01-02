//! L'écriture du fichier d'une note.

use std::sync::Arc;

use super::{
    BULLET, DATE, DATE_FORMAT, DETAILS, DETAILS_END, DONE_TASK, ENCRYPTED, HEADER, HEADER_END,
    HEIGHT, INDENT, LINE_TAGS, NAME, Note, OPEN, QUOTE, REDUCES, SHORTEST_FENCE, SOURCE, SUMMARY,
    SUMMARY_END, TAB, TASK, VERSION, base, is_escapable,
    tags::{color_name, has_unknown_value, highlight_name, read_tag},
};
use crate::tools::notepad::domain::{
    markdown::source::Source,
    text::{
        code_indent::CodeIndent,
        line::{Address, Line},
        line_kind::{CodeLine, LineKind},
        note_text::Lines,
        outline,
        style::Style,
    },
};

/// RG-524 : pour une note chiffrée, ce texte ne va jamais sur le disque.
pub fn write_clear(note: &Note) -> String {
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

pub fn write_header(out: &mut String, version: u32, note: &Note) {
    out.push_str(&format!("{HEADER}{version}\n{NAME}{}\n", note.name));
    if let Some(mark) = note.protection.mark() {
        out.push_str(&format!("{ENCRYPTED}{mark}\n"));
    }
}

pub fn write_lines(out: &mut String, lines: &Lines) {
    // Le niveau des accordéons pas encore fermés.
    let mut open: Vec<u8> = Vec::new();
    let mut fence = String::new();
    // fix-0017 : où finit le bloc de code en cours. Cherché une fois par bloc, et non à chaque ligne.
    let mut block_end = 0;
    for (at, line) in lines.iter().enumerate() {
        while open.last().is_some_and(|level| *level >= line.level()) {
            close_accordion(out, &mut open);
        }
        let indent = INDENT.repeat(usize::from(line.level() - base(&open)));
        match line.kind() {
            LineKind::Code(code) => {
                if outline::starts_block(lines, at) {
                    block_end = outline::block_end(lines, at);
                    fence = format!("{indent}{}", fence_of(&lines[at..block_end]));
                    out.push_str(&fence);
                    write_code_info(out, code);
                    out.push('\n');
                }
                // Tel quel, sans retrait ni échappement.
                out.push_str(line.text());
                out.push('\n');
                if block_end == at + 1 {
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

fn close_accordion(out: &mut String, open: &mut Vec<u8>) {
    if let Some(level) = open.pop() {
        out.push_str(&INDENT.repeat(usize::from(level - base(open))));
        out.push_str(DETAILS_END);
        out.push('\n');
    }
}

/// Le langage, puis ce qui n'est pas comme au départ : le retrait (RG-441), la hauteur (RG-673) et la
/// case (RG-676).
fn write_code_info(out: &mut String, code: &CodeLine) {
    let indent = (code.indent != CodeIndent::default()).then(|| code.indent.written());
    let height = code.height.map(|height| height.lines().to_string());
    let words = [
        code.language.as_deref().map(str::to_owned),
        indent.map(|indent| format!("{TAB}{indent}")),
        height.map(|height| format!("{HEIGHT}{height}")),
        code.reduces.then(|| REDUCES.to_owned()),
    ];
    let words: Vec<String> = words.into_iter().flatten().collect();
    out.push_str(&words.join(" "));
}

/// Un accent grave de plus que le plus long début de ligne du code, comme en Markdown.
pub fn fence_of(block: &[Arc<Line>]) -> String {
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
