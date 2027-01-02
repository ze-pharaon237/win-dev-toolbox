//! La mise en forme pendant la frappe (RG-336, RG-390, RG-391, RG-394, RG-399, RG-424). Sans egui (RG-19).
//! La liste est la même dans l'aide de l'outil (RG-401) et dans `docs/bloc-notes/saisie.md`, ce qu'un
//! test vérifie.

use super::text::{
    line::{Address, Line},
    line_kind::LineKind,
    links,
    outline::DEEPEST,
    style::{Formatting, Size, Style},
};

pub mod markdown_reader;
pub mod note_format;
pub mod source;

#[cfg(test)]
#[path = "markdown_test.rs"]
mod markdown_test;

/// Autour d'un texte. Comme en Markdown, sauf `__` : il n'a pas de souligné, et c'est l'usage de Discord.
pub const MARKS: [(&str, &[Formatting]); 8] = [
    ("**", &[Formatting::Bold]),
    ("*", &[Formatting::Italic]),
    ("***", &[Formatting::Bold, Formatting::Italic]),
    // RG-439 : les mêmes, comme en Markdown.
    ("__", &[Formatting::Bold]),
    ("_", &[Formatting::Italic]),
    ("___", &[Formatting::Bold, Formatting::Italic]),
    ("~~", &[Formatting::Strike]),
    ("`", &[Formatting::Code]),
];
/// RG-518 : au début d'une ligne.
pub const LINE_STARTS: [(&str, Formatting); 6] = [
    ("# ", Formatting::Size(Size::H1)),
    ("## ", Formatting::Size(Size::H2)),
    ("### ", Formatting::Size(Size::H3)),
    ("#### ", Formatting::Size(Size::H4)),
    ("##### ", Formatting::Size(Size::H5)),
    ("###### ", Formatting::Size(Size::H6)),
];
/// RG-336 : au début d'une ligne, ce qui en change le type.
pub const LINE_KINDS: [(&str, LineKind); 5] = [
    (TASK, LineKind::TASK),
    ("- ", LineKind::Bullet),
    ("> ", LineKind::Quote),
    (">> ", LineKind::ACCORDION),
    (CODE_BLOCK, LineKind::CODE),
];
/// RG-780 : aussi après des espaces.
const TASK: &str = "[] ";
/// RG-792 : à la fin d'une ligne, après un espace.
pub const TASK_END: &str = "[]";
/// RG-780 : les espaces d'un niveau.
pub const SPACES_PER_LEVEL: usize = 2;
/// Sans espace : il agit dès son dernier caractère.
const CODE_BLOCK: &str = "```";
/// RG-439 : le Markdown n'a pas de souligné, mais accepte ces balises.
pub const UNDERLINE: [&str; 2] = ["<u>", "</u>"];
/// RG-390 : un lien, avec `texte` et l'adresse à la place des deux mots.
pub const LINK: &str = "[{text}]({address})";
/// RG-394
pub const ESCAPE: &str = "\\";

/// Ajoute toutes les mises en forme d'une marque.
pub fn put_all(formattings: &[Formatting], style: Style) -> Style {
    formattings
        .iter()
        .fold(style, |style, each| each.put(style))
}

/// Ce que devient la ligne.
#[derive(Debug, PartialEq, Eq)]
pub struct Conversion {
    pub line: Line,
    /// La nouvelle place du curseur.
    pub at: usize,
    /// Celle de la suite de la frappe (RG-403).
    pub style: Style,
}

/// À appeler après chaque caractère tapé. `at` est juste après lui.
pub fn convert(line: &Line, at: usize) -> Option<Conversion> {
    // Du code reste tel quel.
    if line.kind().is_code() || line.style_before(at).code {
        return None;
    }
    let start = &line.text()[..at];
    let typed = start.chars().next_back()?;
    if typed == ' '
        && let Some(line) = line.with_word_linked(at - 1)
    {
        // RG-423
        let style = line.style_before(at);
        return Some(Conversion { line, at, style });
    }
    if typed == ' ' || start == CODE_BLOCK || start.strip_prefix(ESCAPE) == Some(CODE_BLOCK) {
        convert_line_start(line, at)
    } else if typed == ')' {
        convert_link(line, at)
    } else if typed == '>' {
        convert_underline(line, at)
    } else {
        convert_mark(line, at, typed)
    }
}

/// Le type que cette marque donne à la ligne. Un titre ou une tâche garde le sien, mais une puce peut
/// devenir une tâche.
fn kind_of(mark: &str, line: &Line) -> Option<LineKind> {
    let (_, kind) = LINE_KINDS.iter().find(|(known, _)| *known == mark)?;
    let is_changed = match line.kind() {
        LineKind::Text => true,
        LineKind::Bullet => *kind == LineKind::TASK,
        _ => false,
    };
    is_changed.then(|| kind.clone())
}

/// RG-792, RG-793 : ce qui reste d'une ligne qui finit par `[]`. `int[]` n'est pas une tâche.
pub fn without_task_end(text: &str) -> Option<&str> {
    let rest = text.trim_end().strip_suffix(TASK_END)?;
    let kept = rest.trim_end();
    (rest.ends_with([' ', '\t']) && !kept.trim_start().is_empty()).then_some(kept)
}

/// RG-792 : la ligne, avec sa case au début. À appeler avec `Entrée`, quand la phrase est finie.
pub fn convert_line_end(line: &Line) -> Option<Line> {
    let kind = kind_of(TASK, line)?;
    let kept = without_task_end(line.text())?.len();
    let is_code = line.style_before(line.text().trim_end().len()).code;
    (!is_code).then(|| line.slice(0..kept).with(kind, line.level()))
}

/// RG-780 : `[] ` après des espaces. Chaque paire compte pour un niveau : l'appelant le ramène à ce que
/// permet la ligne du dessus.
fn convert_indented_task(line: &Line, at: usize) -> Option<Conversion> {
    let start = &line.text()[..at];
    let mark = start.trim_start_matches(' ');
    let spaces = start.len() - mark.len();
    let style = line.style_before(at);
    if spaces == 0 || *line.kind() != LineKind::Text {
        return None;
    }
    if mark.strip_prefix(ESCAPE) == Some(TASK) {
        return Some(without_escape(line, spaces, at, style));
    }
    let deeper = u8::try_from(spaces / SPACES_PER_LEVEL).unwrap_or(DEEPEST);
    let level = line.level().saturating_add(deeper).min(DEEPEST);
    let rest = || line.slice(at..line.text().len());
    (mark == TASK).then(|| Conversion {
        line: rest().with(LineKind::TASK, level),
        at: 0,
        style,
    })
}

fn convert_line_start(line: &Line, at: usize) -> Option<Conversion> {
    let start = &line.text()[..at];
    if start.starts_with(' ') {
        return convert_indented_task(line, at);
    }
    let style = line.style_before(at);
    if let Some(mark) = start.strip_prefix(ESCAPE) {
        let is_mark = LINE_STARTS.iter().any(|(known, _)| *known == mark);
        let is_mark = is_mark || kind_of(mark, line).is_some();
        return is_mark.then(|| without_escape(line, 0, at, style));
    }
    if let Some(kind) = kind_of(start, line) {
        let rest = line.slice(at..line.text().len());
        return Some(Conversion {
            line: rest.with(kind, line.level()),
            at: 0,
            style,
        });
    }
    let (_, size) = LINE_STARTS.iter().find(|(known, _)| *known == start)?;
    let rest = line.slice(at..line.text().len());
    Some(Conversion {
        line: rest.restyled(0..rest.text().len(), |style| size.put(style)),
        at: 0,
        style: size.put(style),
    })
}

fn convert_mark(line: &Line, at: usize, typed: char) -> Option<Conversion> {
    let text = line.text();
    let length = length_of_run(&text[..at], typed);
    let is_same = |mark: &str| mark.starts_with(typed) && mark.len() == length;
    let (_, formattings) = MARKS.iter().find(|(mark, _)| is_same(mark))?;
    let close = at - length;
    // RG-391 : collée au mot.
    if text[..close].chars().next_back()?.is_whitespace() {
        return None;
    }
    // La marque de même longueur la plus proche, et seulement elle : celle d'avant a déjà servi, ou a
    // été laissée telle quelle.
    let mut end = close;
    let open = loop {
        end = text[..end].rfind(typed)? + typed.len_utf8();
        let found = length_of_run(&text[..end], typed);
        if found == length {
            break end - length;
        }
        end -= found;
    };
    if links::ends_in_address(&text[..open]) {
        return None;
    }
    let content = end..close;
    if text[content.clone()].starts_with(char::is_whitespace) {
        return None;
    }
    let style = line.style_before(at);
    match text[..open].chars().next_back() {
        Some('\\') => return Some(without_escape(line, open - ESCAPE.len(), at, style)),
        Some(before) if before.is_alphanumeric() => return None,
        _ => {}
    }
    let content = line.slice(content);
    let mut converted = line.slice(0..open);
    converted
        .append(&content.restyled(0..content.text().len(), |style| put_all(formattings, style)));
    let place = converted.text().len();
    converted.append(&line.slice(at..text.len()));
    Some(Conversion {
        line: converted,
        at: place,
        style,
    })
}

/// RG-439 : `<u>texte</u>`, dès la fin de la seconde balise.
fn convert_underline(line: &Line, at: usize) -> Option<Conversion> {
    let [open, close] = UNDERLINE;
    let before = line.text()[..at].strip_suffix(close)?;
    let start = before.rfind(open)?;
    let content = start + open.len()..before.len();
    if content.is_empty() || links::ends_in_address(&before[..start]) {
        return None;
    }
    let style = line.style_before(at);
    if before[..start].ends_with(ESCAPE) {
        return Some(without_escape(line, start - ESCAPE.len(), at, style));
    }
    let content = line.slice(content);
    let whole = 0..content.text().len();
    let mut converted = line.slice(0..start);
    converted.append(&content.restyled(whole, |style| Formatting::Underline.put(style)));
    let place = converted.text().len();
    converted.append(&line.slice(at..line.text().len()));
    Some(Conversion {
        line: converted,
        at: place,
        style,
    })
}

/// RG-390 : `[texte](https://…)`, dès la dernière parenthèse.
fn convert_link(line: &Line, at: usize) -> Option<Conversion> {
    let text = &line.text()[..at];
    let open = opening_bracket(&text[..at - 1])?;
    let address = &text[open + 1..at - 1];
    if !links::is_address(address) {
        return None;
    }
    let before = text[..open].strip_suffix(']')?;
    let start = before.rfind('[')?;
    let content = start + 1..before.len();
    let shown = &text[content.clone()];
    if shown.is_empty() || shown.trim() != shown || shown.contains(']') {
        return None;
    }
    let style = line.style_before(at);
    match text[..start].chars().next_back() {
        Some('\\') => return Some(without_escape(line, start - ESCAPE.len(), at, style)),
        Some(before) if before.is_alphanumeric() => return None,
        _ => {}
    }
    let content = line.slice(content);
    let mut converted = line.slice(0..start);
    let address = Address::from(address);
    converted.append(&content.linked(0..content.text().len(), Some(&address)));
    let place = converted.text().len();
    converted.append(&line.slice(at..line.text().len()));
    Some(Conversion {
        line: converted,
        at: place,
        style,
    })
}

/// La parenthèse que ferme celle qui suit ce texte. Une adresse peut en contenir d'autres, par paires.
fn opening_bracket(text: &str) -> Option<usize> {
    let mut depth = 0;
    for (at, letter) in text.char_indices().rev() {
        match letter {
            '(' if depth == 0 => return Some(at),
            '(' => depth -= 1,
            ')' => depth += 1,
            letter if letter.is_whitespace() => return None,
            _ => {}
        }
    }
    None
}

/// RG-394 : le `\` a joué son rôle.
fn without_escape(line: &Line, escape: usize, at: usize, style: Style) -> Conversion {
    let mut kept = line.slice(0..escape);
    kept.append(&line.slice(escape + ESCAPE.len()..line.text().len()));
    Conversion {
        line: kept,
        at: at - ESCAPE.len(),
        style,
    }
}

/// Combien de fois `letter` se répète à la fin du texte. Une marque n'a que des caractères d'un octet.
fn length_of_run(text: &str, letter: char) -> usize {
    text.chars().rev().take_while(|c| *c == letter).count()
}
