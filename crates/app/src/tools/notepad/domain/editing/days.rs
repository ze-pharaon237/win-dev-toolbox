//! « Aujourd'hui » et sa flèche : les accordéons datés (RG-340, RG-341, RG-380, RG-755, RG-756).

use std::{ops::Range, sync::Arc};

use chrono::NaiveDate;

use super::{Editing, Selection, formatting::with_default};
use crate::tools::notepad::domain::text::{
    line::Line,
    line_kind::{Accordion, LineKind},
    note_text::Place,
    outline,
};

pub(super) fn date(line: &Line) -> Option<NaiveDate> {
    match line.kind() {
        LineKind::Accordion(accordion) => accordion.date,
        _ => None,
    }
}

impl Editing {
    /// Ouvre l'accordéon de ce jour, ou le crée avec ce titre. Rend la ligne du titre s'il vient d'être créé.
    pub fn open_day(&mut self, day: NaiveDate, title: &str) -> Option<usize> {
        self.history.close_group();
        let lines = self.text.lines();
        // RG-341 : par sa date, même renommé ou placé dans un autre accordéon.
        if let Some(found) = lines.iter().position(|line| date(line) == Some(day)) {
            self.go_to_end_of(found);
            return None;
        }
        let Range { start, end } = self.place_for_day();
        let accordion = Accordion {
            is_open: true,
            date: Some(day),
        };
        let mut title = Line::plain(title).with(LineKind::Accordion(accordion), 0);
        if let Some(default) = self.default_style(title.kind()) {
            title = with_default(&title, default);
        }
        let new = vec![Arc::new(title), Arc::new(Line::empty(LineKind::Text, 1))];
        let after = Selection::at(Place::new(start + 1, 0));
        self.replace_lines(start, end - start, new, None, after);
        Some(start)
    }

    /// RG-340 : le curseur va à la fin de l'accordéon, ouvert.
    fn go_to_end_of(&mut self, line: usize) {
        let lines = self.text.lines();
        let element = outline::element(lines, line);
        if element.len() == 1 {
            let level = outline::allowed_after(Some(&lines[line]));
            let new = vec![Arc::new(Line::empty(LineKind::Text, level))];
            let after = Selection::at(Place::new(line + 1, 0));
            return self.replace_lines(line + 1, 0, new, None, after);
        }
        // Ouvre celui-ci et ceux qui le contiennent, mais pas ceux qu'il contient.
        self.go_to(line + 1);
        let last = element.end - 1;
        let end = Place::new(last, self.text.line(last).text().len());
        self.move_to(end, false);
    }

    /// Les lignes que remplace un nouveau jour, toujours au premier niveau : une ligne vide, ou aucune.
    fn place_for_day(&self) -> Range<usize> {
        let lines = self.text.lines();
        // RG-756 : sans curseur, à la fin de la note.
        let line = if self.is_cursor_placed {
            self.selection.cursor.line
        } else {
            lines.len() - 1
        };
        // RG-755 : après l'élément du premier niveau qui contient cette ligne.
        let top = outline::ancestors(lines, line).last().unwrap_or(line);
        let is_empty = top == line && self.is_empty_line(line);
        let end = outline::element(lines, top).end;
        if is_empty { line..end } else { end..end }
    }
}
