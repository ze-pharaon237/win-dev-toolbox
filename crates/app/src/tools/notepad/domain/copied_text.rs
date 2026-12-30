//! Ce qui vient d'être copié dans le bloc-notes, pour retrouver sa mise en forme (RG-327).
//! Le presse-papiers ne reçoit que du texte simple. Sans egui (RG-19).

use std::sync::Arc;

use super::{line::Line, note_text::Lines};

#[derive(Default)]
pub struct CopiedText {
    lines: Lines,
}

impl CopiedText {
    /// Retient ces lignes, et rend le texte pour le presse-papiers.
    pub fn keep(&mut self, lines: Lines) -> String {
        let text = joined(&lines);
        self.lines = lines;
        text
    }

    /// Ce qu'il faut coller. RG-328 : un texte venu d'ailleurs reste du texte simple. RG-393 : `is_plain`
    /// enlève aussi la mise en forme d'un contenu copié ici.
    pub fn paste(&self, text: &str, is_plain: bool) -> Lines {
        if !is_plain && self.is_same(text) {
            return self.lines.clone();
        }
        // Les fins de ligne de Windows, et celles des anciens Mac.
        let text = text.replace("\r\n", "\n").replace('\r', "\n");
        let lines = text.split('\n');
        lines.map(|line| Arc::new(Line::plain(line))).collect()
    }

    fn is_same(&self, text: &str) -> bool {
        let mut lines = text.split('\n');
        !self.lines.is_empty()
            && self.lines.iter().all(|mine| {
                let line = lines.next();
                line.map(|line| line.strip_suffix('\r').unwrap_or(line)) == Some(mine.text())
            })
            && lines.next().is_none()
    }
}

/// Le texte simple d'une sélection.
fn joined(lines: &Lines) -> String {
    let texts: Vec<&str> = lines.iter().map(|line| line.text()).collect();
    texts.join("\n")
}

/// Pour les tests : tout le texte d'une note.
#[cfg(test)]
pub fn whole(text: &super::note_text::NoteText) -> String {
    joined(text.lines())
}
