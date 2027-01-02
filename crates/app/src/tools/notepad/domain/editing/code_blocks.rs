//! Les blocs de code (RG-334, RG-345, RG-346, RG-409).

use std::{ops::Range, sync::Arc};

use super::{Editing, Selection, history::Group, json_layout};
use crate::{
    core::code_colors::CodeLanguage,
    tools::notepad::domain::{
        copied_text,
        text::{
            code_indent::CodeIndent,
            line::Line,
            line_kind::{CodeLine, LineKind},
            note_text::{Lines, Place},
            outline,
        },
    },
};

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

    /// RG-342 : le langage de ce bloc. RG-378 : rien pour un langage inconnu.
    pub fn language(&self, line: usize) -> Option<CodeLanguage> {
        match self.text.line(line).kind() {
            LineKind::Code(code) => CodeLanguage::find(code.language.as_deref()),
            _ => None,
        }
    }

    /// RG-342 : le code ne change pas.
    pub fn set_language(&mut self, line: usize, language: CodeLanguage) {
        let lines = self.text.lines();
        if !lines[line].kind().is_code() || self.language(line) == Some(language) {
            return;
        }
        self.change_block(line, |code| {
            code.language = language.written().map(Arc::from)
        });
    }

    /// RG-441 : le retrait du bloc de cette ligne.
    pub fn indent(&self, line: usize) -> CodeIndent {
        match self.text.line(line).kind() {
            LineKind::Code(code) => code.indent,
            _ => CodeIndent::default(),
        }
    }

    /// RG-441 : le code ne change pas.
    pub fn set_indent(&mut self, line: usize, indent: CodeIndent) {
        if self.text.line(line).kind().is_code() && self.indent(line) != indent {
            self.change_block(line, |code| code.indent = indent);
        }
    }

    /// RG-441 : celui des prochains blocs.
    pub fn set_new_indent(&mut self, indent: CodeIndent) {
        self.new_indent = indent;
    }

    fn change_block(&mut self, line: usize, change: impl Fn(&mut CodeLine)) {
        self.history.close_group();
        let lines = self.text.lines();
        let block = outline::block(lines, line);
        let new = lines[block.clone()].iter();
        let new = new.map(|line| {
            let mut kind = line.kind().clone();
            if let LineKind::Code(code) = &mut kind {
                change(code);
            }
            Arc::new(Line::clone(line).with(kind, line.level()))
        });
        let new = new.collect();
        self.replace_lines(block.start, block.len(), new, None, self.selection);
    }

    /// RG-442 : met en page le JSON de ce bloc. Rend le numéro de la ligne incorrecte, dans le bloc.
    pub fn format_json(&mut self, line: usize) -> Result<(), usize> {
        let code = self.code(line);
        let formatted = json_layout::format(&code, self.indent(line).text())?;
        if formatted == code {
            return Ok(());
        }
        self.history.close_group();
        let block = outline::block(self.text.lines(), line);
        let first = self.text.line(block.start);
        let (first_kind, level) = (first.kind().clone(), first.level());
        let next_kind = first_kind.next();
        let new = formatted.split('\n').enumerate().map(|(at, text)| {
            let kind = if at == 0 { &first_kind } else { &next_kind };
            Arc::new(Line::plain(text).with(kind.clone(), level))
        });
        let new = new.collect();
        let after = Selection::at(Place::new(block.start, 0));
        self.replace_lines(block.start, block.len(), new, None, after);
        Ok(())
    }

    /// RG-425 : le choix d'un langage dans le menu du bouton.
    pub fn choose_language(&mut self, language: CodeLanguage) {
        if self.is_in_code() {
            self.set_language(self.selection.start().line, language);
        } else {
            self.toggle_code_block(language);
        }
    }

    /// RG-409 : le bouton « Bloc de code ». RG-425 : avec le dernier langage choisi.
    pub fn toggle_code_block(&mut self, language: CodeLanguage) {
        let language: Option<Arc<str>> = language.written().map(Arc::from);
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
            let kind = LineKind::Code(CodeLine {
                language,
                indent: self.new_indent,
                starts_block: true,
                is_expanded: false,
                height: None,
                reduces: false,
            });
            let block = Arc::new(Line::empty(kind, level));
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
                language: language.clone(),
                indent: self.new_indent,
                starts_block: at == 0,
                is_expanded: false,
                height: None,
                reduces: false,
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
        let indent = self.indent(start.line);
        if is_deeper && start.line == end.line {
            // RG-441 : jusqu'au prochain multiple.
            let before = &self.text.line(start.line).text()[..start.at];
            let indent = Arc::new(Line::plain(indent.after(before)));
            return self.replace_selection(vec![indent], None);
        }
        let lines = &self.text.lines()[start.line..=end.line];
        // Ce que chaque ligne gagne ou perd à son début.
        let indents: Vec<usize> = lines
            .iter()
            .map(|line| {
                if is_deeper {
                    0
                } else {
                    indent.removed(line.text())
                }
            })
            .collect();
        if !is_deeper && indents.iter().all(|indent| *indent == 0) {
            return;
        }
        let new = lines.iter().zip(&indents).map(|(line, removed)| {
            let text = line.text();
            let text = if is_deeper && !text.is_empty() {
                format!("{}{text}", indent.text())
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
        let level = first.level();
        // RG-342, RG-441 : le langage et le retrait ont pu changer là-bas.
        let kind = match (first.kind(), lines[0].kind()) {
            (LineKind::Code(mine), LineKind::Code(code)) => LineKind::Code(CodeLine {
                language: code.language.clone(),
                indent: code.indent,
                ..mine.clone()
            }),
            _ => first.kind().clone(),
        };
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
