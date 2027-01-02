//! Ranger par date les accordéons du jour (F-104, RG-784 à RG-791).

use std::{cmp::Reverse, ops::Range, sync::Arc};

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use super::{Editing, Selection, days::date};
use crate::tools::notepad::domain::text::{
    line::Line,
    line_kind::LineKind,
    note_text::{Lines, Place},
    outline,
};

#[cfg(test)]
#[path = "days_order_test.rs"]
mod days_order_test;

/// RG-784 : en dessous, il n'y a rien à ranger.
pub const LEAST_DAYS: usize = 2;

/// RG-785. Ces noms sont ceux de `settings.toml` : ils ne changent plus.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DaysOrder {
    #[default]
    OldestFirst,
    NewestFirst,
}

impl DaysOrder {
    pub const ALL: [Self; 2] = [Self::OldestFirst, Self::NewestFirst];
}

/// RG-786 : la partie de la note à ranger.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DaysPart {
    #[default]
    Whole,
    AboveCursor,
    BelowCursor,
    Selection,
}

impl DaysPart {
    pub const ALL: [Self; 4] = [
        Self::Whole,
        Self::AboveCursor,
        Self::BelowCursor,
        Self::Selection,
    ];
}

/// Ce qu'un rangement changerait.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DaysPlan {
    /// Les accordéons datés du premier niveau, dans l'ordre de la note.
    days: Vec<(NaiveDate, Range<usize>)>,
    /// Pour chaque place, lequel de `days` y va.
    wanted: Vec<usize>,
    /// RG-789 : ceux qui sont dans un autre élément.
    pub nested: usize,
    /// RG-791 : la première ligne de ce qui reste entre eux.
    pub between: Vec<usize>,
}

impl DaysPlan {
    pub fn count(&self) -> usize {
        self.days.len()
    }

    /// RG-787 : la première et la dernière date.
    pub fn dates(&self) -> Option<(NaiveDate, NaiveDate)> {
        let dates = || self.days.iter().map(|(date, _)| *date);
        dates().min().zip(dates().max())
    }

    /// RG-787 : combien changeront de place.
    pub fn moved(&self) -> usize {
        let places = self.wanted.iter().enumerate();
        places.filter(|(place, day)| place != *day).count()
    }
}

/// RG-784 : les accordéons datés du premier niveau.
pub fn count_days(lines: &[Arc<Line>]) -> usize {
    let first_level = lines.iter().filter(|line| line.level() == 0);
    first_level.filter(|line| date(line).is_some()).count()
}

/// Une ligne sans rien, ni dessous.
fn is_blank(lines: &[Arc<Line>], element: &Range<usize>) -> bool {
    let line = &lines[element.start];
    element.len() == 1 && *line.kind() == LineKind::Text && line.text().trim().is_empty()
}

impl Editing {
    /// RG-787 : ce que ferait `sort_days`, sans rien changer.
    pub fn days_plan(&self, part: DaysPart, order: DaysOrder) -> DaysPlan {
        let lines = self.text.lines();
        let Range { start, end } = self.lines_of(part);
        let mut plan = DaysPlan::default();
        // Ce qui suit le dernier jour trouvé : entre deux jours seulement s'il en vient un autre.
        let mut waiting = Vec::new();
        let mut at = start;
        while at < end {
            let element = outline::element(lines, at);
            at = element.end;
            let inside = &lines[element.start + 1..element.end];
            plan.nested += inside.iter().filter(|line| date(line).is_some()).count();
            if let Some(date) = date(&lines[element.start]) {
                plan.between.append(&mut waiting);
                plan.days.push((date, element));
            } else if !plan.days.is_empty() && !is_blank(lines, &element) {
                waiting.push(element.start);
            }
        }
        plan.wanted = (0..plan.days.len()).collect();
        // RG-788 : ces deux tris laissent deux dates égales dans leur ordre.
        match order {
            DaysOrder::OldestFirst => plan.wanted.sort_by_key(|day| plan.days[*day].0),
            DaysOrder::NewestFirst => plan.wanted.sort_by_key(|day| Reverse(plan.days[*day].0)),
        }
        plan
    }

    /// RG-786 : des éléments entiers du premier niveau.
    fn lines_of(&self, part: DaysPart) -> Range<usize> {
        let lines = self.text.lines();
        let top = |line| {
            let top = outline::ancestors(lines, line).last().unwrap_or(line);
            outline::element(lines, top)
        };
        let cursor = self.selection.cursor.line;
        match part {
            DaysPart::Whole => 0..lines.len(),
            DaysPart::AboveCursor => 0..top(cursor).end,
            DaysPart::BelowCursor => top(cursor).start..lines.len(),
            DaysPart::Selection => {
                let (start, end) = (self.selection.start(), self.selection.end());
                // Une sélection qui s'arrête au début d'une ligne n'en prend rien.
                let is_outside = end.at == 0 && end.line > start.line;
                let last = end.line - usize::from(is_outside);
                top(start.line).start..top(last).end
            }
        }
    }

    /// RG-788, RG-790 : les jours échangent leurs places. Le reste ne bouge pas.
    pub fn sort_days(&mut self, part: DaysPart, order: DaysOrder) {
        let DaysPlan { days, wanted, .. } = self.days_plan(part, order);
        let changed = || (0..days.len()).filter(|place| wanted[*place] != *place);
        let (Some(first), Some(last)) = (changed().next(), changed().next_back()) else {
            return;
        };
        self.history.close_group();
        let lines = self.text.lines();
        let (start, end) = (days[first].1.start, days[last].1.end);
        let cursor = self.selection.cursor;
        let mut after = cursor;
        let mut new: Lines = Vec::with_capacity(end - start);
        let mut copied = start;
        for place in first..=last {
            let (slot, day) = (&days[place].1, &days[wanted[place]].1);
            // Ce qui est entre deux jours garde sa place, mais ses lignes peuvent se décaler.
            for part in [copied..slot.start, day.clone()] {
                if part.contains(&cursor.line) {
                    after.line = start + new.len() + cursor.line - part.start;
                }
                new.extend_from_slice(&lines[part]);
            }
            copied = slot.end;
        }
        // RG-756 : ranger ne place pas le curseur.
        let is_cursor_placed = self.is_cursor_placed;
        let after = Selection::at(Place::new(after.line, after.at));
        self.replace_lines(start, end - start, new, None, after);
        self.is_cursor_placed = is_cursor_placed;
    }
}
