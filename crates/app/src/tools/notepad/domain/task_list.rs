//! Les tâches d'une note, dans son ordre, avec leur emplacement (RG-373, RG-374). Sans egui (RG-19).

use std::{collections::BTreeSet, sync::Arc};

use super::{line::Line, line_kind::LineKind};

#[cfg(test)]
#[path = "task_list_test.rs"]
mod task_list_test;

/// Une ligne de la vue des tâches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Row {
    /// RG-374 : où se trouvent les tâches qui suivent, de l'extérieur vers l'intérieur. Des numéros de
    /// lignes de la note.
    Place(Vec<usize>),
    Task {
        line: usize,
        is_done: bool,
    },
}

fn state(line: &Line) -> Option<bool> {
    match line.kind() {
        LineKind::Task { is_done } => Some(*is_done),
        _ => None,
    }
}

/// RG-373 : les accordéons repliés comptent aussi.
pub fn left(lines: &[Arc<Line>]) -> usize {
    let states = lines.iter().filter_map(|line| state(line));
    states.filter(|is_done| !is_done).count()
}

/// Les tâches à montrer. `kept` : celles que je viens de cocher dans cette vue (RG-376).
pub fn rows(lines: &[Arc<Line>], shows_all: bool, kept: &BTreeSet<usize>) -> Vec<Row> {
    let mut rows = Vec::new();
    // Les lignes qui contiennent la ligne en cours.
    let mut place: Vec<usize> = Vec::new();
    let mut shown_place = None;
    for (at, line) in lines.iter().enumerate() {
        while place
            .last()
            .is_some_and(|above| lines[*above].level() >= line.level())
        {
            place.pop();
        }
        if let Some(is_done) = state(line)
            && (shows_all || !is_done || kept.contains(&at))
        {
            if shown_place.as_ref() != Some(&place) {
                // Une tâche du premier niveau, en haut de la note, n'est nulle part.
                if !place.is_empty() || shown_place.is_some() {
                    rows.push(Row::Place(place.clone()));
                }
                shown_place = Some(place.clone());
            }
            rows.push(Row::Task { line: at, is_done });
        }
        if line.kind().is_container() {
            place.push(at);
        }
    }
    rows
}
