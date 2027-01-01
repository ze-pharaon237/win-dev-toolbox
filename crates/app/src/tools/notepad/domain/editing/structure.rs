//! `Entrée`, `Tab` et le type des lignes (RG-334, RG-335, RG-339, RG-408, RG-409).

use std::{ops::Range, sync::Arc};

use super::{Editing, Selection, formatting::with_default};
use crate::tools::notepad::domain::text::{
    line::Line,
    line_kind::LineKind,
    note_text::{Lines, Place},
    outline::{self, DEEPEST},
    style::Style,
};

impl Editing {
    /// `Entrée`. RG-403 : la nouvelle ligne est sans mise en forme.
    pub fn start_line(&mut self) {
        let lines = self.text.lines();
        let (start, end) = self.covered();
        let line = &lines[start.line];
        let kind = line.kind().clone();
        let has_selection = !self.selection.is_empty();
        if !has_selection && line.text().is_empty() && self.leaves_on_enter(start.line) {
            return self.set_kind(start.line, LineKind::Text);
        }
        if !has_selection && start.at == 0 && !line.text().is_empty() && !kind.is_code() {
            // Au début d'une ligne : elle descend telle quelle, avec ce qu'elle contient.
            let above = Line::empty(kind.next(), line.level());
            let new = vec![Arc::new(above), Arc::clone(line)];
            let after = Selection::at(Place::new(start.line + 1, 0));
            return self.replace_lines(start.line, 1, new, None, after);
        }
        let (first, rest) = self.around_selection();
        let kind = first.kind().clone();
        let mut end_line = end.line + 1;
        let mut new: Lines = vec![Arc::new(first)];
        let mut level = new[0].level();
        if kind.is_closed() {
            // RG-335 : juste en dessous de l'accordéon entier.
            end_line = end_line.max(outline::element(lines, start.line).end);
            new.extend(lines[end.line + 1..end_line].iter().cloned());
        } else if matches!(kind, LineKind::Accordion(_)) || rest.text().is_empty() {
            level = self.level_below(start.line);
        }
        let mut next = Line::empty(kind.next(), level);
        next.append(&rest);
        new.push(Arc::new(next));
        let after = Selection::at(Place::new(start.line + new.len() - 1, 0));
        self.replace_lines(start.line, end_line - start.line, new, None, after);
        // RG-681 : une ligne vide a déjà le sien.
        let is_empty = self.text.line(self.selection.cursor.line).text().is_empty();
        self.typing_style = (!is_empty).then(Style::default);
    }

    /// Une tâche ou une puce vide redevient un texte. RG-410 : la dernière ligne d'un bloc de code aussi.
    fn leaves_on_enter(&self, line: usize) -> bool {
        let lines = self.text.lines();
        match lines[line].kind() {
            LineKind::Task { .. } | LineKind::Bullet | LineKind::Quote => true,
            LineKind::Code(_) => {
                !self.is_code_only
                    && !outline::starts_block(lines, line)
                    && outline::block_end(lines, line) == line + 1
            }
            LineKind::Text | LineKind::Accordion(_) => false,
        }
    }

    /// Le niveau d'une ligne ajoutée juste sous celle-ci, sans lui prendre ce qu'elle contient.
    pub(super) fn level_below(&self, line: usize) -> u8 {
        let lines = self.text.lines();
        let is_accordion = matches!(lines[line].kind(), LineKind::Accordion(_));
        if is_accordion || outline::has_content(lines, line) {
            outline::allowed_after(Some(&lines[line]))
        } else {
            lines[line].level()
        }
    }

    // --- Niveaux ---

    /// Les éléments sélectionnés, entiers (RG-408).
    fn selected_elements(&self) -> Range<usize> {
        let lines = self.text.lines();
        let (start, end) = (self.selection.start().line, self.selection.end().line);
        let start = if lines[start].kind().is_code() {
            outline::block(lines, start).start
        } else {
            start
        };
        start..outline::element(lines, end).end
    }

    /// RG-334 : `Tab`, et `Maj` + `Tab` si `is_deeper` est faux.
    pub fn change_level(&mut self, is_deeper: bool) {
        if self.is_in_one_block() {
            return self.indent_code(is_deeper);
        }
        let range = self.selected_elements();
        let lines = self.text.lines();
        let selected = &lines[range.clone()];
        let above = range.start.checked_sub(1).map(|above| &*lines[above]);
        let level = selected[0].level();
        let by = if is_deeper {
            // RG-333 : un onzième niveau est refusé, pour toute la sélection.
            let deepest = selected.iter().map(|line| line.level()).max();
            if level >= outline::allowed_after(above) || deepest >= Some(DEEPEST) {
                return;
            }
            1
        } else {
            -1
        };
        let new = outline::shifted(selected, by);
        if selected
            .iter()
            .zip(&new)
            .all(|(old, new)| Arc::ptr_eq(old, new))
        {
            return;
        }
        self.replace_lines(range.start, range.len(), new, None, self.selection);
    }

    // --- Type des lignes ---

    /// Celui de la ligne du curseur, pour les boutons de la barre (RG-332).
    pub fn kind_here(&self) -> &LineKind {
        self.text.line(self.selection.cursor.line).kind()
    }

    /// En une action, sans toucher au texte.
    pub(super) fn set_kind(&mut self, line: usize, kind: LineKind) {
        let old = self.text.line(line);
        let new = Line::clone(old).with(kind, old.level());
        self.replace_lines(line, 1, vec![Arc::new(new)], None, self.selection);
    }

    /// RG-409 : les boutons « Tâche » et « Puce ».
    pub fn toggle_kind(&mut self, wanted: &LineKind) {
        self.history.close_group();
        let (start, end) = (self.selection.start().line, self.selection.end().line);
        let lines = &self.text.lines()[start..=end];
        let is_alone = start == end;
        let is_same = |line: &Line| match (line.kind(), wanted) {
            (LineKind::Task { .. }, LineKind::Task { .. }) => true,
            (kind, wanted) => kind == wanted,
        };
        // Le titre d'un accordéon ne change que s'il est seul : ce qu'il cache ne se voit pas.
        let changes = |at: usize| {
            let line = &lines[at];
            let is_shown = self.shown_instead(start + at).is_none();
            match line.kind() {
                LineKind::Code(_) => false,
                LineKind::Accordion(_) => is_alone,
                _ => is_shown && (is_alone || !line.text().is_empty()),
            }
        };
        let changed: Vec<bool> = (0..lines.len()).map(changes).collect();
        if !changed.contains(&true) {
            return;
        }
        let mut selected = lines.iter().zip(&changed).filter(|(_, changes)| **changes);
        let kind = if selected.all(|(line, _)| is_same(line)) {
            LineKind::Text
        } else {
            wanted.clone()
        };
        let new = lines.iter().zip(&changed).map(|(line, changes)| {
            // Une tâche déjà terminée le reste.
            if !changes || (is_same(line) && kind == *wanted) {
                return Arc::clone(line);
            }
            let line = Line::clone(line).with(kind.clone(), line.level());
            Arc::new(match self.default_style(&kind) {
                Some(default) => with_default(&line, default),
                None => line,
            })
        });
        let new = new.collect();
        self.replace_lines(start, end - start + 1, new, None, self.selection);
    }

    /// RG-339
    pub fn toggle_done(&mut self, line: usize) {
        if let LineKind::Task { is_done } = *self.text.line(line).kind() {
            self.history.close_group();
            self.set_kind(line, LineKind::Task { is_done: !is_done });
        }
    }
}
