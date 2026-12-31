//! Ce qui vient d'être copié dans le bloc-notes, pour retrouver sa mise en forme (RG-327).
//! Le presse-papiers ne reçoit que du texte simple. Sans egui (RG-19).

use std::sync::Arc;

use super::text::{line::Line, line_kind::LineKind, note_text::Lines};

#[cfg(test)]
#[path = "copied_text_test.rs"]
mod copied_text_test;

/// RG-327 : le retrait de chaque niveau.
const INDENT: &str = "  ";

#[derive(Default)]
pub struct CopiedText {
    lines: Lines,
}

impl CopiedText {
    /// Retient ces lignes, et rend le texte pour le presse-papiers.
    pub fn keep(&mut self, mut lines: Lines) -> String {
        if let [only] = &mut lines[..] {
            // Un morceau de ligne n'est que du texte.
            *only = Arc::new(Line::clone(only).with(LineKind::Text, 0));
        }
        let text = texts(&lines).join("\n");
        self.lines = lines;
        text
    }

    /// Ce qu'il faut coller. RG-328 : un texte venu d'ailleurs reste du texte simple. RG-393 : `is_plain`
    /// enlève aussi la mise en forme d'un contenu copié ici.
    pub fn paste(&self, text: &str, is_plain: bool) -> Lines {
        if !is_plain && self.is_mine(text) {
            return self.lines.clone();
        }
        // Les fins de ligne de Windows, et celles des anciens Mac.
        let text = text.replace("\r\n", "\n").replace('\r', "\n");
        let lines = text.split('\n');
        lines.map(|line| Arc::new(Line::plain(line))).collect()
    }

    /// Ce texte vient d'être copié dans le bloc-notes.
    pub fn is_mine(&self, text: &str) -> bool {
        let mut lines = text.split('\n');
        let base = base(&self.lines);
        !self.lines.is_empty()
            && self.lines.iter().all(|mine| {
                let line = lines.next();
                let line = line.map(|line| line.strip_suffix('\r').unwrap_or(line));
                let rest = line.and_then(|line| line.strip_prefix(&*mark(mine, base)));
                rest == Some(mine.text())
            })
            && lines.next().is_none()
    }
}

/// Le plus petit niveau de ces lignes : il n'a pas de retrait.
fn base(lines: &[Arc<Line>]) -> u8 {
    let levels = lines.iter().map(|line| line.level());
    levels.min().unwrap_or_default()
}

/// Ce qui précède le texte d'une ligne copiée (RG-327).
fn mark(line: &Line, base: u8) -> String {
    let mark = match line.kind() {
        LineKind::Task { is_done: false } => "- [ ] ",
        LineKind::Task { is_done: true } => "- [x] ",
        LineKind::Bullet => "- ",
        LineKind::Quote => "> ",
        LineKind::Text | LineKind::Accordion(_) | LineKind::Code(_) => "",
    };
    format!("{}{mark}", INDENT.repeat(usize::from(line.level() - base)))
}

/// Le texte simple de chaque ligne d'une sélection. RG-346 : un bloc de code seul n'a aucun retrait.
pub fn texts(lines: &[Arc<Line>]) -> Vec<String> {
    let base = base(lines);
    let texts = lines.iter();
    texts.map(|line| mark(line, base) + line.text()).collect()
}

/// Pour les tests : le texte de toute la note, sans les marques.
#[cfg(test)]
pub fn whole(text: &super::text::note_text::NoteText) -> String {
    let texts: Vec<&str> = text.lines().iter().map(|line| line.text()).collect();
    texts.join("\n")
}
