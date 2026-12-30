//! Des notes tirées au hasard, toujours les mêmes d'un lancement à l'autre. Sans dépendance.

use std::sync::Arc;

use chrono::NaiveDate;

use super::{
    code_indent::CodeIndent,
    line::Line,
    line_kind::{Accordion, CodeLine, LineKind},
    note_text::Lines,
    outline,
    style::{Formatting, Highlight, Size, Style, TextColor},
};

/// Xorshift : bien assez de hasard pour un test.
pub struct Random(u64);

impl Random {
    pub fn new() -> Self {
        Self(42)
    }

    /// De 0 à `limit`, sans `limit`.
    pub fn below(&mut self, limit: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % limit as u64).expect("a small number")
    }

    pub fn pick<T: Copy>(&mut self, all: &[T]) -> T {
        all[self.below(all.len())]
    }

    /// Une place entre deux caractères.
    pub fn place(&mut self, text: &str) -> usize {
        let places = text.char_indices().map(|(at, _)| at);
        let places: Vec<_> = places.chain([text.len()]).collect();
        self.pick(&places)
    }

    pub fn formatting(&mut self) -> Formatting {
        match self.below(8) {
            0 => Formatting::Bold,
            1 => Formatting::Italic,
            2 => Formatting::Underline,
            3 => Formatting::Strike,
            4 => Formatting::Code,
            5 => Formatting::Color(Some(self.pick(&TextColor::ALL))),
            6 => Formatting::Highlight(Some(self.pick(&Highlight::ALL))),
            _ => Formatting::Size(self.pick(&Size::ALL)),
        }
    }

    pub fn text(&mut self) -> String {
        (0..self.below(9)).map(|_| self.pick(&PIECES)).collect()
    }

    pub fn line(&mut self) -> Line {
        let mut line = Line::plain(self.text());
        for _ in 0..self.below(5) {
            let mut ends = [self.place(line.text()), self.place(line.text())];
            ends.sort_unstable();
            let formatting = self.formatting();
            line = line.restyled(ends[0]..ends[1], |style: Style| formatting.put(style));
        }
        for _ in 0..self.below(3) {
            let mut ends = [self.place(line.text()), self.place(line.text())];
            ends.sort_unstable();
            let address = self.pick(&ADDRESSES).map(Arc::from);
            line = line.linked(ends[0]..ends[1], address.as_ref());
        }
        line
    }

    /// RG-323, RG-333 : des lignes de tous les types, chacune à un niveau possible.
    pub fn lines(&mut self, count: usize) -> Lines {
        let mut lines = Lines::new();
        while lines.len() < count {
            let previous = lines.last().map(|line| &**line);
            let level = self.below(usize::from(outline::allowed_after(previous)) + 1);
            let level = u8::try_from(level).expect("a small level");
            let kind = match self.below(6) {
                0 => {
                    let day = u32::try_from(self.below(28)).expect("a day") + 1;
                    let date = NaiveDate::from_ymd_opt(2026, 12, day);
                    LineKind::Accordion(Accordion {
                        is_open: self.below(2) == 0,
                        date: date.filter(|_| self.below(2) == 0),
                    })
                }
                1 => LineKind::Task {
                    is_done: self.below(2) == 0,
                },
                2 => LineKind::Bullet,
                4 => LineKind::Quote,
                3 => {
                    let language = self.pick(&[None, Some("java"), Some("cobol 85")]);
                    let indent = self.pick(&CodeIndent::ALL);
                    for at in 0..1 + self.below(4) {
                        let kind = LineKind::Code(CodeLine {
                            language: language.map(Arc::from),
                            indent,
                            starts_block: at == 0,
                            is_expanded: false,
                        });
                        lines.push(Arc::new(Line::plain(self.text()).with(kind, level)));
                    }
                    continue;
                }
                _ => LineKind::Text,
            };
            lines.push(Arc::new(self.line().with(kind, level)));
        }
        lines
    }
}

/// RG-348 : avec de quoi fermer un lien trop tôt. Rien : un lien enlevé.
const ADDRESSES: [Option<&str>; 5] = [
    None,
    Some("https://exemple.test/a"),
    Some("http://exemple.test/a_(b)"),
    Some("https://exemple.test/)](\\\\)*\\"),
    Some("https://é.test/[x]?**~~`"),
];

/// RG-377 : tout ce qui a un sens dans le format, et de quoi le fabriquer par hasard.
pub const PIECES: [&str; 64] = [
    "*",
    "**",
    "***",
    "_",
    "__",
    "~",
    "~~",
    "~/dossier",
    "`",
    "```",
    "````",
    "<",
    ">",
    "</details>",
    "<details open><summary>",
    "</summary>",
    "<c:red>",
    "</c>",
    "<s:title>",
    "<u>",
    "</u>",
    "> ",
    ">> ",
    "<c:violet>",
    "<T>",
    "c:red>",
    "\\",
    "\\\\",
    "C:\\temp",
    "\\*",
    "\\ ",
    " ",
    "  ",
    "- ",
    "-",
    "- [ ] ",
    "- [x] ",
    "[ ] ",
    "[x] ",
    "[",
    "]",
    "(",
    ")",
    "](",
    "[INFO]",
    "[a](https://exemple.test)",
    "[a](",
    "[a](https://exemple.test/b_(c)) ",
    "https://exemple.test",
    "é",
    "e\u{301}",
    "😀",
    "👩\u{200d}💻",
    "\u{a0}",
    "\u{feff}",
    "|",
    "#",
    "a",
    "mot",
    "sauver_base_2.sh",
    "---",
    "\t",
    "\u{2028}",
    "ngblays-note: 1",
];
