//! Les blocs de code (RG-334, RG-345, RG-346, RG-409).

use std::{ops::Range, sync::Arc};

use super::{Editing, Selection};
use crate::tools::notepad::domain::{
    copied_text,
    history::Group,
    line::Line,
    line_kind::{CodeLine, LineKind},
    note_text::{Lines, Place},
    outline,
};

/// RG-334 : le retrait que `Tab` ajoute dans le code.
const INDENT: &str = "    ";

impl Editing {
    /// RG-345 : un bloc agrandi, à part de sa note.
    pub fn of_block(lines: Lines) -> Self {
        Self {
            is_code_only: true,
            ..Self::new(outline::shifted(&lines, i16::MIN))
        }
    }

    pub fn is_code_only(&self) -> bool {
        self.is_code_only
    }

    /// RG-328
    pub fn is_in_code(&self) -> bool {
        self.text.line(self.selection.start().line).kind().is_code()
    }

    /// RG-346 : le code d'un bloc, tel quel.
    pub fn code(&self, line: usize) -> String {
        let lines = self.text.lines();
        copied_text::texts(&lines[outline::block(lines, line)]).join("\n")
    }

    pub(super) fn is_in_one_block(&self) -> bool {
        let lines = self.text.lines();
        let (start, end) = (self.selection.start().line, self.selection.end().line);
        lines[start].kind().is_code() && outline::block(lines, start).contains(&end)
    }

    /// RG-409 : le bouton « Bloc de code ».
    pub fn toggle_code_block(&mut self) {
        self.history.close_group();
        let lines = self.text.lines();
        let line = self.selection.cursor.line;
        if self.is_in_one_block() {
            // Il redevient du texte.
            let block = outline::block(lines, line);
            let new = lines[block.clone()].iter();
            let new = new.map(|line| Line::clone(line).with(LineKind::Text, line.level()));
            let new = new.map(Arc::new).collect();
            return self.replace_lines(block.start, block.len(), new, None, self.selection);
        }
        if self.selection.is_empty() {
            let (range, level) = self.place_for_new();
            let block = Arc::new(Line::empty(LineKind::CODE, level));
            let after = Selection::at(Place::new(range.start, 0));
            return self.replace_lines(range.start, range.len(), vec![block], None, after);
        }
        // Les lignes sélectionnées, comme si elles étaient copiées puis collées dans un bloc.
        let (start, end) = self.covered();
        let level = lines[start.line].level();
        let end_line = outline::element(lines, end.line).end;
        let end_line = if lines[end.line].kind().is_code() {
            end_line
        } else {
            end.line + 1
        };
        let start_line = if lines[start.line].kind().is_code() {
            outline::block(lines, start.line).start
        } else {
            start.line
        };
        let texts = copied_text::texts(&lines[start_line..end_line]);
        let new = texts.into_iter().enumerate().map(|(at, text)| {
            let code = CodeLine {
                starts_block: at == 0,
                ..CodeLine::default()
            };
            Arc::new(Line::plain(text).with(LineKind::Code(code), level))
        });
        let new: Lines = new.collect();
        let last = new.len() - 1;
        let after = Selection::at(Place::new(start_line + last, new[last].text().len()));
        self.replace_lines(start_line, end_line - start_line, new, None, after);
    }

    /// `Tab` et `Maj` + `Tab` dans du code.
    pub(super) fn indent_code(&mut self, is_deeper: bool) {
        let (start, end) = (self.selection.start(), self.selection.end());
        if is_deeper && start.line == end.line {
            let indent = Arc::new(Line::plain(INDENT));
            return self.replace_selection(vec![indent], None);
        }
        let lines = &self.text.lines()[start.line..=end.line];
        // Ce que chaque ligne gagne ou perd à son début.
        let indents: Vec<usize> = lines
            .iter()
            .map(|line| if is_deeper { 0 } else { indent(line.text()) })
            .collect();
        if !is_deeper && indents.iter().all(|indent| *indent == 0) {
            return;
        }
        let new = lines.iter().zip(&indents).map(|(line, removed)| {
            let text = line.text();
            let text = if is_deeper && !text.is_empty() {
                format!("{INDENT}{text}")
            } else {
                text[*removed..].to_owned()
            };
            Arc::new(Line::plain(text).with(line.kind().clone(), line.level()))
        });
        let new: Lines = new.collect();
        let moved = |place: Place| {
            let at = place.line - start.line;
            if is_deeper {
                let added = new[at].text().len() - lines[at].text().len();
                return Place::new(place.line, place.at + added);
            }
            Place::new(place.line, place.at.saturating_sub(indents[at]))
        };
        let after = Selection {
            anchor: moved(self.selection.anchor),
            cursor: moved(self.selection.cursor),
        };
        self.replace_lines(start.line, new.len(), new, None, after);
    }

    /// RG-345 : ce qui a changé dans le bloc agrandi revient dans la note. Le tout compte pour une
    /// seule action. Rend la nouvelle place du bloc.
    pub fn replace_block(&mut self, block: &Range<usize>, lines: &Lines) -> Range<usize> {
        let first = self.text.line(block.start);
        let (kind, level) = (first.kind().clone(), first.level());
        let new = lines.iter().enumerate().map(|(at, line)| {
            let kind = if at == 0 { kind.clone() } else { kind.next() };
            Arc::new(Line::clone(line).with(kind, level))
        });
        let after = Selection::at(Place::new(block.start, 0));
        self.replace_lines(
            block.start,
            block.len(),
            new.collect(),
            Some(Group::Enlarged),
            after,
        );
        block.start..block.start + lines.len()
    }
}

/// Le retrait à enlever au début d'une ligne : une tabulation, ou jusqu'à quatre espaces.
fn indent(text: &str) -> usize {
    if text.starts_with('\t') {
        return 1;
    }
    let spaces = text.bytes().take_while(|byte| *byte == b' ').count();
    spaces.min(INDENT.len())
}
