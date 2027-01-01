//! La mise en forme de la sélection, ou de la suite de la frappe (RG-329, RG-330, RG-332).

use std::{ops::Range, sync::Arc};

use super::Editing;
use crate::{
    core::letters,
    tools::notepad::domain::{
        default_styles::{DefaultStyle, DefaultStyles},
        text::{
            line::Line,
            line_kind::LineKind,
            note_text::{Lines, Place},
            style::{Formatting, Style},
        },
    },
};

/// RG-679 : toute la ligne.
pub(super) fn with_default(line: &Line, default: DefaultStyle) -> Line {
    line.restyled(0..line.text().len(), |style| default.add_to(style))
}

impl Editing {
    pub fn set_default_styles(&mut self, styles: DefaultStyles) {
        self.default_styles = styles;
    }

    /// RG-683 : rien dans un fichier Markdown modifié sur place.
    pub(super) fn default_style(&self, kind: &LineKind) -> Option<DefaultStyle> {
        self.default_styles
            .of(kind)
            .filter(|_| !self.is_markdown_only)
    }

    /// Celle de l'endroit où est le curseur, ou du début de la sélection.
    pub fn style_here(&self) -> Style {
        let Place { line, at } = self.selection.start();
        let line = self.text.line(line);
        if line.kind().is_code() {
            return Style::default();
        }
        if self.selection.is_empty() {
            // RG-681 : une ligne encore vide prend le style par défaut, quel que soit le moment où j'y écris.
            let default = self
                .default_style(line.kind())
                .filter(|_| line.text().is_empty());
            self.typing_style.unwrap_or_else(|| {
                default.map_or_else(|| line.style_before(at), DefaultStyle::style)
            })
        } else {
            let next = letters::next(line.text(), at);
            line.style_before(next)
        }
    }

    /// Met, ou enlève si tout ce qui est sélectionné l'a déjà.
    pub fn toggle(&mut self, formatting: Formatting) {
        let is_everywhere = if self.selection.is_empty() {
            formatting.is_in(self.style_here())
        } else {
            self.selected_parts().all(|(line, range)| {
                let line = self.text.line(line);
                let mut runs = line.runs_in(range);
                line.kind().is_code() || runs.all(|(_, style)| formatting.is_in(style))
            })
        };
        if is_everywhere {
            self.change_style(|style| formatting.remove(style));
        } else {
            self.put(formatting);
        }
    }

    pub fn put(&mut self, formatting: Formatting) {
        self.change_style(|style| formatting.put(style));
    }

    fn change_style(&mut self, change: impl Fn(Style) -> Style) {
        self.history.close_group();
        if self.selection.is_empty() {
            // RG-330 : pas dans un bloc de code.
            if self.text.line(self.selection.cursor.line).kind().is_code() {
                return;
            }
            self.typing_style = Some(change(self.style_here()));
            return;
        }
        self.change_parts(|line, range| line.restyled(range, &change));
    }

    /// Change la part sélectionnée de chaque ligne, en une action.
    pub(super) fn change_parts(&mut self, change: impl Fn(&Line, Range<usize>) -> Line) {
        let new = self.selected_parts().map(|(index, range)| {
            let line = self.text.line(index);
            let restyled = change(line, range);
            // Une ligne inchangée reste partagée.
            if restyled == **line {
                Arc::clone(line)
            } else {
                Arc::new(restyled)
            }
        });
        let new: Lines = new.collect();
        let start = self.selection.start().line;
        let old = &self.text.lines()[start..start + new.len()];
        if old.iter().zip(&new).all(|(old, new)| Arc::ptr_eq(old, new)) {
            return;
        }
        self.replace_lines(start, new.len(), new, None, self.selection);
    }

    /// La part de chaque ligne qui est sélectionnée.
    pub(super) fn selected_parts(&self) -> impl Iterator<Item = (usize, Range<usize>)> + '_ {
        let (start, end) = (self.selection.start(), self.selection.end());
        (start.line..=end.line).map(move |line| {
            let from = if line == start.line { start.at } else { 0 };
            let to = if line == end.line {
                end.at
            } else {
                self.text.line(line).text().len()
            };
            (line, from..to)
        })
    }
}
