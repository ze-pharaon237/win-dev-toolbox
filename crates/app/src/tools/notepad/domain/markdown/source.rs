//! Le source d'une note ou d'un `.md` : ce qui est vraiment écrit, et ce qui ne va pas (ADR 0048, RG-464,
//! RG-465). Sans egui (RG-19).

use std::sync::Arc;

use super::{markdown_reader, note_format};
use crate::tools::notepad::domain::{
    shortcuts::Shortcut,
    text::{
        code_indent::CodeIndent,
        line::Line,
        line_kind::{CodeLine, LineKind},
        note_text::Lines,
    },
};

#[cfg(test)]
#[path = "source_test.rs"]
mod source_test;

/// Les mots de l'en-tête du fichier : ils ne changent plus.
const NOTE: &str = "note";
const MARKDOWN: &str = "markdown";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceFormat {
    /// Du Markdown et les balises de l'appli.
    Note,
    /// Un fichier modifié sur place. Tout texte est du Markdown valable.
    Markdown,
}

impl SourceFormat {
    pub fn find(mark: &str) -> Option<Self> {
        match mark {
            NOTE => Some(Self::Note),
            MARKDOWN => Some(Self::Markdown),
            _ => None,
        }
    }
}

/// Une erreur du source, et sa ligne, à partir de 0. RG-15 : ce qui y est écrit n'est pas cité.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Problem {
    pub line: usize,
    pub kind: ProblemKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProblemKind {
    /// Un accordéon jamais fermé.
    OpenAccordion,
    /// Un `</details>` en trop.
    ExtraAccordionEnd,
    NoTitle,
    /// `</summary>` manque au bout de la ligne.
    OpenTitle,
    BadDate,
    /// Autre chose que `open` ou `date=`.
    UnknownWord,
    /// `<c:bleu>` au lieu de `<c:blue>`.
    UnknownValue,
    /// Une balise jamais fermée sur sa ligne.
    OpenTag,
    /// Une balise fermée sans être ouverte.
    ExtraTagEnd,
    /// Un bloc de code jamais fermé.
    OpenCode,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    pub format: SourceFormat,
    /// Un seul bloc de texte brut, tel que l'éditeur l'affiche.
    pub lines: Lines,
}

impl Source {
    pub fn new<'a>(format: SourceFormat, texts: impl Iterator<Item = &'a str>) -> Self {
        let code = |starts_block| {
            LineKind::Code(CodeLine {
                // Celui de chaque niveau dans une note.
                indent: CodeIndent::Two,
                starts_block,
                ..CodeLine::default()
            })
        };
        let lines = texts.enumerate();
        let lines = lines.map(|(at, text)| Arc::new(Line::plain(text).with(code(at == 0), 0)));
        let mut lines: Lines = lines.collect();
        if lines.is_empty() {
            lines.push(Arc::new(Line::empty(code(true), 0)));
        }
        Self { format, lines }
    }

    pub fn of_note(lines: &Lines) -> Self {
        let text = note_format::write_source(lines);
        Self::new(SourceFormat::Note, text.split('\n'))
    }

    pub fn of_markdown(text: &str) -> Self {
        Self::new(SourceFormat::Markdown, text.split('\n'))
    }

    fn texts(&self) -> impl Iterator<Item = &str> {
        self.lines.iter().map(|line| line.text())
    }

    pub fn text(&self) -> String {
        self.texts().collect::<Vec<_>>().join("\n")
    }

    pub fn has_same_text(&self, other: &Self) -> bool {
        self.texts().eq(other.texts())
    }

    /// Les lignes mises en forme, et la première erreur. Ce qui est mal écrit y reste du texte (RG-359).
    pub fn read(&self) -> (Lines, Option<Problem>) {
        match self.format {
            SourceFormat::Note => note_format::read_source(self.texts()),
            SourceFormat::Markdown => (markdown_reader::read_lines(&self.text()), None),
        }
    }

    /// Le mot de l'en-tête du fichier. RG-469 : rien pour une note sans erreur, qui est une note ordinaire.
    pub fn mark(&self) -> Option<&'static str> {
        match self.format {
            SourceFormat::Note => self.read().1.map(|_| NOTE),
            SourceFormat::Markdown => Some(MARKDOWN),
        }
    }
}

/// RG-463, RG-468 : les autres boutons mettent en forme, et sont grisés dans le source.
pub fn allows(shortcut: Shortcut) -> bool {
    matches!(
        shortcut,
        Shortcut::Search | Shortcut::Export | Shortcut::NewNote
    )
}
