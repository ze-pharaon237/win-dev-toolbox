//! Du hasard pour les tests, toujours le même d'un lancement à l'autre. Sans dépendance.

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

    pub fn text(&mut self) -> String {
        (0..self.below(9)).map(|_| self.pick(&PIECES)).collect()
    }
}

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
