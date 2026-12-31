//! Une note en Markdown courant, celui de CommonMark et de GitHub (RG-367, RG-377, RG-428).

use std::sync::Arc;

use crate::tools::notepad::domain::{
    markdown::note_format,
    text::{line::Line, line_kind::LineKind, outline},
};
use line_marks::{FIXED_SPACE, Writing, write_line};

mod line_marks;

#[cfg(test)]
#[path = "markdown_file_test.rs"]
mod markdown_file_test;

/// Le Markdown n'a pas plus de niveaux de titre.
const DEEPEST_TITLE: usize = 6;
/// Le retrait de ce qui est placé sous une puce ou une tâche : la largeur de « - ».
const INDENT: &str = "  ";
const HARD_BREAK: &str = "  \n";
const RULE: &str = "---";

/// Ce qui vient d'être écrit.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Last {
    Nothing,
    Paragraph,
    Item,
    Quote,
    /// Un titre, un trait ou un bloc de code.
    Block,
}

/// Ce qui contient la ligne en cours.
struct Container {
    level: u8,
    is_accordion: bool,
}

struct MarkdownFile {
    out: String,
    last: Last,
    /// Les lignes vides de la note, pas encore écrites.
    blanks: usize,
    containers: Vec<Container>,
    /// RG-428 : un accordéon vient de finir.
    needs_rule: bool,
}

pub fn write(lines: &[Arc<Line>]) -> String {
    let mut file = MarkdownFile {
        out: String::new(),
        last: Last::Nothing,
        blanks: 0,
        containers: Vec::new(),
        needs_rule: false,
    };
    let mut at = 0;
    while at < lines.len() {
        let end = if lines[at].kind().is_code() {
            outline::block_end(lines, at)
        } else {
            at + 1
        };
        file.add(&lines[at..end]);
        at = end;
    }
    file.out
}

impl MarkdownFile {
    /// Une ligne, ou tout un bloc de code.
    fn add(&mut self, lines: &[Arc<Line>]) {
        let line = &lines[0];
        let is_nested = self.leave_containers(line.level());
        if *line.kind() == LineKind::Text && line.text().trim().is_empty() {
            self.blanks += 1;
            return;
        }
        let is_accordion = matches!(line.kind(), LineKind::Accordion(_));
        let is_closed_here = std::mem::take(&mut self.needs_rule);
        if is_closed_here && !is_accordion {
            self.start(Last::Block, false);
            self.out.push_str(RULE);
        }
        match line.kind() {
            LineKind::Text if let Some(level) = line.title_level() => {
                self.start(Last::Block, false);
                self.write_title(line, level);
            }
            LineKind::Text => {
                self.start(Last::Paragraph, is_nested);
                write_line(&mut self.out, line, false);
            }
            LineKind::Accordion(_) => {
                self.start(Last::Block, false);
                self.write_accordion_title(line);
            }
            LineKind::Task { is_done } => {
                self.start(Last::Item, is_nested);
                self.out
                    .push_str(if *is_done { "- [x] " } else { "- [ ] " });
                write_item(&mut self.out, line, false);
            }
            LineKind::Bullet => {
                self.start(Last::Item, is_nested);
                self.out.push_str("- ");
                write_item(&mut self.out, line, false);
            }
            LineKind::Quote => {
                self.start(Last::Quote, is_nested);
                self.out.push_str("> ");
                write_item(&mut self.out, line, false);
            }
            LineKind::Code(code) => {
                self.start(Last::Block, false);
                self.write_code(lines, code.language.as_deref().unwrap_or_default());
            }
        }
        if line.kind().is_container() {
            self.containers.push(Container {
                level: line.level(),
                is_accordion,
            });
        }
    }

    /// Rend vrai si la ligne est dans le même conteneur que la précédente, ou juste dedans.
    fn leave_containers(&mut self, level: u8) -> bool {
        let count = self.containers.len();
        while let Some(last) = self.containers.pop_if(|last| last.level >= level) {
            self.needs_rule |= last.is_accordion;
        }
        self.containers.len() == count
    }

    fn indent(&self) -> String {
        let lists = self.containers.iter().filter(|each| !each.is_accordion);
        INDENT.repeat(lists.count())
    }

    /// Ce qui sépare cet élément du précédent, puis son retrait.
    fn start(&mut self, next: Last, is_nested: bool) {
        let blanks = std::mem::take(&mut self.blanks);
        let separator = match (self.last, next) {
            (Last::Nothing, _) => "",
            _ if blanks > 0 => "\n\n",
            // Un texte sous un texte, ou sous sa puce.
            (Last::Paragraph | Last::Item, Last::Paragraph) if is_nested => HARD_BREAK,
            (Last::Quote, Last::Quote) if is_nested => HARD_BREAK,
            (Last::Item, Last::Item) => "\n",
            // Le texte était sous la puce précédente.
            (Last::Paragraph, Last::Item) if !is_nested => "\n",
            _ => "\n\n",
        };
        self.out.push_str(separator);
        if self.last != Last::Nothing {
            self.out.push_str(&"\n".repeat(blanks.saturating_sub(1)));
        }
        self.out.push_str(&self.indent());
        self.last = next;
    }

    fn write_accordion_title(&mut self, line: &Line) {
        let above = self.containers.iter().filter(|each| each.is_accordion);
        let depth = above.count() + 1;
        if depth > DEEPEST_TITLE {
            return write_item(&mut self.out, line, true);
        }
        self.write_title(line, depth);
    }

    /// `level` : le nombre de `#`.
    fn write_title(&mut self, line: &Line, level: usize) {
        self.out.push_str(&"#".repeat(level));
        self.out.push(' ');
        let start = self.out.len();
        write_item(&mut self.out, line, false);
        // Des « # » à la fin d'un titre seraient enlevés.
        if self.out[start..].ends_with('#') {
            self.out.insert(self.out.len() - 1, '\\');
        }
    }

    fn write_code(&mut self, lines: &[Arc<Line>], language: &str) {
        let indent = self.indent();
        let fence = note_format::fence_of(lines);
        self.out.push_str(&fence);
        self.out.push_str(language);
        for line in lines {
            self.out.push('\n');
            if !line.text().is_empty() {
                self.out.push_str(&indent);
                self.out.push_str(line.text());
            }
        }
        self.out.push('\n');
        self.out.push_str(&indent);
        self.out.push_str(&fence);
    }
}

/// Comme `write_line`, pour un élément qui reste visible même vide.
fn write_item(out: &mut String, line: &Line, is_bold: bool) {
    if line.text().trim().is_empty() {
        out.push(FIXED_SPACE);
    } else {
        write_line(out, line, is_bold);
    }
}

/// Une ligne sans sa marque, pour un fichier Markdown modifié sur place (RG-445). `protects` : ce qui a un
/// sens en Markdown y reste du texte.
pub fn marked_line(line: &Line, protects: bool) -> String {
    let writing = if protects {
        Writing::Protected
    } else {
        Writing::AsTyped
    };
    let text = line.text();
    let start = text.len() - text.trim_start().len();
    let mut out = text[..start].to_owned();
    line_marks::write_marks(&mut out, line, start, false, writing);
    out.push_str(&text[text.trim_end().len().max(start)..]);
    out
}
