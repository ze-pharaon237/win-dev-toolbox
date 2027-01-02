//! « Aujourd'hui » et sa flèche : les accordéons datés (RG-340, RG-341, RG-380, RG-406).

use std::sync::Arc;

use chrono::NaiveDate;

use super::{Editing, Selection, formatting::with_default};
use crate::tools::notepad::domain::text::{
    line::Line,
    line_kind::{Accordion, LineKind},
    note_text::Place,
    outline,
};

fn date(line: &Line) -> Option<NaiveDate> {
    match line.kind() {
        LineKind::Accordion(accordion) => accordion.date,
        _ => None,
    }
}

impl Editing {
    /// Ouvre l'accordéon de ce jour, ou le crée avec ce titre. `today` décide de sa place.
    pub fn open_day(&mut self, day: NaiveDate, today: NaiveDate, title: &str) {
        self.history.close_group();
        let lines = self.text.lines();
        // RG-341 : par sa date, même renommé ou placé dans un autre accordéon.
        if let Some(found) = lines.iter().position(|line| date(line) == Some(day)) {
            return self.go_to_end_of(found);
        }
        let at = if day == today { 0 } else { self.place_for(day) };
        let accordion = Accordion {
            is_open: true,
            date: Some(day),
        };
        let mut title = Line::plain(title).with(LineKind::Accordion(accordion), 0);
        if let Some(default) = self.default_style(title.kind()) {
            title = with_default(&title, default);
        }
        let new = vec![Arc::new(title), Arc::new(Line::empty(LineKind::Text, 1))];
        // Dans une note vide, sa seule ligne ne sert à rien.
        let removed = usize::from(self.text.is_empty());
        let after = Selection::at(Place::new(at + 1, 0));
        self.replace_lines(at, removed, new, None, after);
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

    /// RG-380 : du plus récent au plus ancien, parmi ceux du premier niveau qui ont une date.
    fn place_for(&self, day: NaiveDate) -> usize {
        let lines = self.text.lines();
        let mut last = None;
        for (at, line) in lines.iter().enumerate() {
            if let Some(other) = date(line).filter(|_| line.level() == 0) {
                if other < day {
                    return at;
                }
                last = Some(at);
            }
        }
        last.map_or(0, |last| outline::element(lines, last).end)
    }
}
