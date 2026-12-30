//! Le fichier d'une note : du Markdown et quelques balises (RG-359, RG-377, RG-381). Sans egui (RG-19).
//! La lecture et l'écriture sont ici, et seulement ici. L'échappement est celui du format entier : les
//! lignes des prochaines livraisons (`- `, `<details>`…) sont déjà protégées.

use std::{str, sync::Arc};

use super::{
    line::Line,
    note_text::Lines,
    style::{Highlight, Size, Style, TextColor},
};

#[cfg(test)]
#[path = "note_format_test.rs"]
mod note_format_test;

const HEADER: &str = "ngblays-note: ";
const VERSION: u32 = 1;
const NAME: &str = "name: ";
const HEADER_END: &str = "---";
/// La plus longue balise connue est bien plus courte. Évite de parcourir toute une ligne pour chaque `<`.
const LONGEST_TAG: usize = 24;
/// Les balises des accordéons.
const LINE_TAGS: [&str; 4] = ["<details", "</details>", "<summary>", "</summary>"];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Note {
    pub name: String,
    pub lines: Lines,
}

/// Pourquoi un fichier n'est pas lu. RG-15 : son contenu n'est pas cité.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormatError {
    NotANote,
    /// Écrit par une version plus récente de l'appli.
    Newer,
}

pub fn write(note: &Note) -> String {
    let size: usize = note.lines.iter().map(|line| line.text().len() + 1).sum();
    let mut out = String::with_capacity(size + size / 8);
    out.push_str(&format!(
        "{HEADER}{VERSION}\n{NAME}{}\n{HEADER_END}\n",
        note.name
    ));
    for line in &note.lines {
        write_line(&mut out, line);
        out.push('\n');
    }
    out
}

pub fn read(bytes: &[u8]) -> Result<Note, FormatError> {
    let text = str::from_utf8(bytes).map_err(|_| FormatError::NotANote)?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    // Un éditeur de Windows a pu changer toutes les fins de ligne.
    let first = text.split('\n').next().unwrap_or_default();
    let is_crlf = first.ends_with('\r');
    let mut lines = text.split_terminator('\n').map(|line| {
        let without = is_crlf.then(|| line.strip_suffix('\r')).flatten();
        without.unwrap_or(line)
    });
    let version = lines.next().and_then(|line| line.strip_prefix(HEADER));
    let version: u32 = version
        .and_then(|version| version.trim().parse().ok())
        .ok_or(FormatError::NotANote)?;
    if version > VERSION {
        return Err(FormatError::Newer);
    }
    let mut name = String::new();
    loop {
        let line = lines.next().ok_or(FormatError::NotANote)?;
        if line == HEADER_END {
            break;
        }
        if let Some(written) = line.strip_prefix(NAME) {
            name = written.to_owned();
        }
    }
    let mut lines: Lines = lines.map(|line| Arc::new(read_line(line))).collect();
    if lines.is_empty() {
        lines.push(Arc::default());
    }
    Ok(Note { name, lines })
}

// --- Écrire ---

fn write_line(out: &mut String, line: &Line) {
    let mut style = Style::default();
    for (range, next_style) in line.runs() {
        write_change(out, style, next_style);
        style = next_style;
        let is_line_start = range.start == 0;
        let part = &line.text()[range];
        // Ce qui est déjà recopié de ce morceau.
        let mut copied = 0;
        for (at, letter) in part.char_indices() {
            // La plupart des caractères n'ont jamais de sens dans le format.
            if letter.is_ascii_punctuation() || letter == ' ' {
                let rest = &part[at..];
                if must_escape(letter, rest, is_line_start && at == 0) {
                    out.push_str(&part[copied..at]);
                    out.push('\\');
                    copied = at;
                }
            }
        }
        out.push_str(&part[copied..]);
    }
    write_change(out, style, Style::default());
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
        '-' => starts_line && next.is_none_or(|next| next == ' '),
        _ => false,
    }
}

fn is_escapable(letter: char) -> bool {
    letter.is_ascii_punctuation() || letter == ' '
}

/// RG-359 : une balise inconnue n'en est pas une, et reste telle quelle dans le fichier.
fn starts_known_tag(rest: &str) -> bool {
    LINE_TAGS.iter().any(|tag| rest.starts_with(tag)) || read_tag(rest, Style::default()).is_some()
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
    tag(from.size != to.size, 's', size_name(to.size));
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

fn read_line(source: &str) -> Line {
    let mut line = Line::default();
    let mut style = Style::default();
    // Le texte ordinaire est ajouté d'un bloc.
    let mut start = 0;
    let mut at = 0;
    while let Some(found) = source[at..].find(['*', '`', '~', '<', '\\']) {
        at += found;
        let rest = &source[at..];
        let (length, next_style) = if let Some(after) = rest.strip_prefix('\\') {
            if let Some(escaped) = after.chars().next().filter(|next| is_escapable(*next)) {
                line.push(&source[start..at], style);
                start = at + 1;
                at = start + escaped.len_utf8();
            } else {
                at += 1;
            }
            continue;
        } else if let Some(read) = read_mark(rest, style) {
            read
        } else {
            at += 1;
            continue;
        };
        line.push(&source[start..at], style);
        style = next_style;
        at += length;
        start = at;
    }
    line.push(&source[start..], style);
    line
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

/// `None` pour une balise inconnue : elle s'affiche comme du texte (RG-359).
fn read_tag(rest: &str, mut style: Style) -> Option<(usize, Style)> {
    let inside = rest.strip_prefix('<')?;
    let end = inside
        .bytes()
        .take(LONGEST_TAG)
        .position(|byte| byte == b'>')?;
    match &inside[..end] {
        "u" => style.underline = true,
        "/u" => style.underline = false,
        "/c" => style.color = None,
        "/m" => style.highlight = None,
        "/s" => style.size = Size::Normal,
        tag => {
            let (letter, name) = tag.split_once(':')?;
            match letter {
                "c" => {
                    let mut all = TextColor::ALL.into_iter();
                    style.color = Some(all.find(|color| color_name(*color) == name)?);
                }
                "m" => {
                    let mut all = Highlight::ALL.into_iter();
                    let found = all.find(|highlight| highlight_name(*highlight) == name)?;
                    style.highlight = Some(found);
                }
                "s" => {
                    let mut all = Size::ALL.into_iter();
                    style.size = all.find(|size| size_name(*size) == Some(name))?;
                }
                _ => return None,
            }
        }
    }
    // « < » et « > ».
    Some((end + 2, style))
}

// --- Les noms écrits dans le fichier : ils ne changent plus ---

fn color_name(color: TextColor) -> &'static str {
    match color {
        TextColor::Red => "red",
        TextColor::Orange => "orange",
        TextColor::Green => "green",
        TextColor::Blue => "blue",
        TextColor::Gray => "gray",
    }
}

fn highlight_name(highlight: Highlight) -> &'static str {
    match highlight {
        Highlight::Yellow => "yellow",
        Highlight::Green => "green",
        Highlight::Blue => "blue",
        Highlight::Red => "red",
    }
}

fn size_name(size: Size) -> Option<&'static str> {
    match size {
        Size::Small => Some("small"),
        Size::Normal => None,
        Size::Large => Some("large"),
        Size::Title => Some("title"),
    }
}
