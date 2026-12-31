//! La mise en forme d'une ligne de Markdown (RG-440), avec les règles de CommonMark : une marque
//! s'ouvre et se ferme selon les caractères qui la touchent. Sans egui (RG-19).

use std::sync::Arc;

use crate::tools::notepad::domain::{
    markdown::{UNDERLINE, put_all},
    text::{
        line::{Address, Line},
        links,
        style::{Formatting, Style},
    },
};

/// Une partie du texte, dont les marques sont trouvées ensuite.
struct Node {
    line: Line,
    added: Vec<Formatting>,
    link: Option<Address>,
    run: Option<Run>,
}

/// Des marques identiques qui se suivent.
struct Run {
    mark: char,
    /// Ce qui n'a pas encore servi.
    count: usize,
    length: usize,
    opens: bool,
    closes: bool,
}

/// `base` : la mise en forme de toute la ligne, pour un titre.
pub fn read(text: &str, base: Style) -> Line {
    if !text.contains(['\\', '`', '*', '_', '~', '[', '<']) {
        return Line::styled(text, base);
    }
    let mut nodes = Nodes {
        text,
        base,
        list: Vec::new(),
        plain: 0,
        underline: None,
    };
    nodes.split();
    nodes.pair();
    let mut line = Line::default();
    for node in nodes.list {
        let whole = 0..node.line.text().len();
        let start = line.text().len();
        line.append(
            &node
                .line
                .restyled(whole, |style| put_all(&node.added, style)),
        );
        if let Some(link) = node.link {
            line = line.linked(start..line.text().len(), Some(&link));
        }
    }
    line
}

struct Nodes<'a> {
    text: &'a str,
    base: Style,
    list: Vec<Node>,
    /// Le début du texte ordinaire pas encore rangé.
    plain: usize,
    /// Le `<u>` ouvert.
    underline: Option<usize>,
}

impl Nodes<'_> {
    fn split(&mut self) {
        let mut at = 0;
        while let Some(letter) = self.text[at..].chars().next() {
            at = self.read_at(at, letter).unwrap_or(at + letter.len_utf8());
        }
        self.flush(at);
        // Son `</u>` était dans du code, par exemple.
        if let Some(open) = self.underline {
            self.list[open].line = Line::styled(UNDERLINE[0], self.base);
        }
    }

    /// Range ce qui commence à `at`, et rend sa fin. Rien pour un caractère ordinaire.
    fn read_at(&mut self, at: usize, letter: char) -> Option<usize> {
        let rest = &self.text[at..];
        match letter {
            '\\' => {
                let next = rest[1..].chars().next();
                next.filter(char::is_ascii_punctuation)?;
                self.flush(at);
                // Le caractère protégé devient le début du texte ordinaire.
                self.plain = at + 1;
                Some(at + 2)
            }
            '`' => self.read_code(at),
            '*' | '_' | '~' => Some(self.read_run(at, letter)),
            '<' => self.read_tag(at),
            '[' => self.read_link(at),
            '!' if rest.starts_with("![") => link_end(rest, 1).map(|(_, end)| at + end),
            'h' | 'H' => links::bare_address(self.text, at),
            _ => None,
        }
    }

    fn flush(&mut self, end: usize) {
        if self.plain < end {
            let line = Line::styled(&self.text[self.plain..end], self.base);
            self.push(line);
        }
        self.plain = end;
    }

    fn push(&mut self, line: Line) {
        self.list.push(Node {
            line,
            added: Vec::new(),
            link: None,
            run: None,
        });
    }

    fn read_code(&mut self, at: usize) -> Option<usize> {
        let rest = &self.text[at..];
        let after = rest.trim_start_matches('`');
        let length = rest.len() - after.len();
        let mut from = 0;
        while let Some(start) = after[from..].find('`') {
            let start = from + start;
            let closing = after[start..].len() - after[start..].trim_start_matches('`').len();
            if closing == length {
                let code = &after[..start];
                // Une espace de chaque côté sépare le code de ses accents graves.
                let inner = code
                    .strip_prefix(' ')
                    .and_then(|code| code.strip_suffix(' '));
                let inner = inner.filter(|inner| !inner.trim().is_empty());
                self.flush(at);
                let style = Formatting::Code.put(self.base);
                self.push(Line::styled(inner.unwrap_or(code), style));
                self.plain = at + length + start + closing;
                return Some(self.plain);
            }
            from = start + closing;
        }
        // Jamais fermé : du texte.
        Some(at + length)
    }

    fn read_run(&mut self, at: usize, mark: char) -> usize {
        let rest = &self.text[at..];
        let length = rest.len() - rest.trim_start_matches(mark).len();
        let end = at + length;
        let before = self.text[..at].chars().next_back();
        let after = self.text[end..].chars().next();
        if mark == '~' && length != 2 {
            return end;
        }
        let is_space = |near: Option<char>| near.is_none_or(char::is_whitespace);
        let is_other = |near: Option<char>| {
            near.is_some_and(|near| !near.is_alphanumeric() && !near.is_whitespace())
        };
        let touches = |inside, outside| {
            !is_space(inside) && (!is_other(inside) || is_space(outside) || is_other(outside))
        };
        let (left, right) = (touches(after, before), touches(before, after));
        // `un_nom` : un « _ » n'agit pas au milieu d'un mot.
        let is_strict = mark == '_';
        self.flush(at);
        self.push(Line::default());
        self.plain = end;
        if let Some(node) = self.list.last_mut() {
            node.run = Some(Run {
                mark,
                count: length,
                length,
                opens: left && (!is_strict || !right || is_other(before)),
                closes: right && (!is_strict || !left || is_other(after)),
            });
        }
        end
    }

    fn read_tag(&mut self, at: usize) -> Option<usize> {
        let rest = &self.text[at..];
        let [open, close] = UNDERLINE;
        if rest.starts_with(open) && self.underline.is_none() {
            self.flush(at);
            self.underline = Some(self.list.len());
            self.push(Line::default());
            self.plain = at + open.len();
            return Some(self.plain);
        }
        if rest.starts_with(close)
            && let Some(start) = self.underline.take()
        {
            self.flush(at);
            for node in &mut self.list[start..] {
                node.added.push(Formatting::Underline);
            }
            self.plain = at + close.len();
            return Some(self.plain);
        }
        let end = rest.find('>')?;
        let inside = &rest[1..end];
        if links::is_address(inside) {
            self.flush(at);
            self.push(Line::styled(inside, self.base));
            if let Some(node) = self.list.last_mut() {
                node.link = Some(Address::from(inside));
            }
            self.plain = at + end + 1;
            return Some(self.plain);
        }
        // Une autre balise reste telle quelle, avec ses attributs.
        let is_tag =
            inside.starts_with(|first: char| first.is_ascii_alphabetic() || "/!".contains(first));
        is_tag.then_some(at + end + 1)
    }

    /// RG-348 : seules les adresses en `http` sont des liens. Les autres restent du texte.
    fn read_link(&mut self, at: usize) -> Option<usize> {
        let rest = &self.text[at..];
        let (text_end, end) = link_end(rest, 0)?;
        let text = &rest[1..text_end];
        let address = without_escapes(&rest[text_end + 2..end - 1]);
        if text.trim().is_empty() || !links::is_address(&address) {
            return Some(at + end);
        }
        self.flush(at);
        self.push(read(text, self.base));
        if let Some(node) = self.list.last_mut() {
            node.link = Some(Arc::from(address));
        }
        self.plain = at + end;
        Some(self.plain)
    }

    /// Associe chaque marque qui ferme à celle qui l'ouvre.
    fn pair(&mut self) {
        let mut open: Vec<usize> = Vec::new();
        for at in 0..self.list.len() {
            while let Some((place, used)) = self.opening(&open, at) {
                let start = open[place];
                let formatting = match (self.mark(at), used) {
                    ('~', _) => Formatting::Strike,
                    (_, 2) => Formatting::Bold,
                    _ => Formatting::Italic,
                };
                for node in &mut self.list[start + 1..at] {
                    node.added.push(formatting);
                }
                // Ce qui s'était ouvert entre les deux ne se fermera plus.
                open.truncate(place + 1);
                for place in [start, at] {
                    if let Some(run) = &mut self.list[place].run {
                        run.count -= used;
                    }
                }
                if self.list[start]
                    .run
                    .as_ref()
                    .is_some_and(|run| run.count == 0)
                {
                    open.pop();
                }
            }
            let run = self.list[at].run.as_ref();
            if run.is_some_and(|run| run.opens && run.count > 0) {
                open.push(at);
            }
        }
        // Une marque qui n'a pas servi est un texte.
        for node in &mut self.list {
            if let Some(run) = &node.run {
                let left = run.mark.to_string().repeat(run.count);
                node.line = Line::styled(&left, self.base);
            }
        }
    }

    fn mark(&self, at: usize) -> char {
        self.list[at].run.as_ref().map_or(' ', |run| run.mark)
    }

    /// Dans `open`, ce que la marque `at` ferme, et combien de caractères servent.
    fn opening(&self, open: &[usize], at: usize) -> Option<(usize, usize)> {
        let closing = self.list[at].run.as_ref()?;
        if !closing.closes || closing.count == 0 {
            return None;
        }
        let place = open.iter().rposition(|start| {
            let Some(run) = &self.list[*start].run else {
                return false;
            };
            // La règle de CommonMark pour `*un**deux*`.
            let is_double = run.closes || closing.opens;
            let is_mixed = (run.length + closing.length).is_multiple_of(3)
                && !(run.length.is_multiple_of(3) && closing.length.is_multiple_of(3));
            run.mark == closing.mark && !(is_double && is_mixed)
        })?;
        let opening = self.list[open[place]].run.as_ref()?;
        let used = if opening.count >= 2 && closing.count >= 2 {
            2
        } else {
            1
        };
        Some((place, used))
    }
}

/// Pour `[texte](adresse)`, dont le crochet est à `open` : où finit le texte, puis le tout.
fn link_end(rest: &str, open: usize) -> Option<(usize, usize)> {
    let text_end = open + closing(&rest[open..], '[', ']')?;
    let after = rest[text_end + 1..]
        .starts_with('(')
        .then_some(text_end + 1)?;
    let end = after + closing(&rest[after..], '(', ')')?;
    Some((text_end, end + 1))
}

/// Où se referme ce qui s'ouvre au début de ce texte.
fn closing(text: &str, open: char, close: char) -> Option<usize> {
    let mut depth = 0_usize;
    let mut is_escaped = false;
    for (at, letter) in text.char_indices() {
        if is_escaped {
            is_escaped = false;
        } else if letter == '\\' {
            is_escaped = true;
        } else if letter == open {
            depth += 1;
        } else if letter == close {
            depth -= 1;
            if depth == 0 {
                return Some(at);
            }
        }
    }
    None
}

fn without_escapes(address: &str) -> String {
    let mut out = String::with_capacity(address.len());
    let mut letters = address.chars().peekable();
    while let Some(letter) = letters.next() {
        let next = letters.next_if(|next| letter == '\\' && next.is_ascii_punctuation());
        out.push(next.unwrap_or(letter));
    }
    out
}
