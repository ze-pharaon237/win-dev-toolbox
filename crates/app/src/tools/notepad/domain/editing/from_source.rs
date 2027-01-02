//! Ce qui a changé dans le source revient dans la mise en forme (RG-466).

use std::sync::Arc;

use super::{Editing, Selection};
use crate::tools::notepad::domain::text::{
    line::Line,
    line_kind::LineKind,
    note_text::{Lines, NoteText, Place},
    visible_lines,
};

impl Editing {
    /// RG-464 : le texte d'où viennent ces lignes, si le source d'un fichier Markdown l'a changé.
    pub fn file_text(&self) -> Option<&Arc<str>> {
        self.file_text.as_ref()
    }

    /// Ce texte vient d'une copie de secours.
    pub fn set_file_text(&mut self, text: Arc<str>) {
        self.file_text = Some(text);
    }

    /// Une seule action, même si tout a changé. `texts` : le texte d'un fichier Markdown, avant et après.
    pub fn apply_source(&mut self, mut lines: Lines, texts: Option<[Arc<str>; 2]>) {
        self.history.close_group();
        let old = self.text.lines();
        let is_markdown = texts.is_some();
        let same = |(old, new): &(&Arc<Line>, &Arc<Line>)| is_same(old, new, is_markdown);
        let start = old.iter().zip(&lines).take_while(same).count();
        let most = old.len().min(lines.len()) - start;
        let ends = old.iter().rev().zip(lines.iter().rev());
        let end = ends.take_while(same).count().min(most);
        let removed = old.len() - start - end;
        if removed == 0 && lines.len() == old.len() && texts.is_none() {
            return;
        }
        let after = Selection::at(self.shown_in(&lines, self.selection.cursor));
        let new = lines.drain(start..lines.len() - end).collect();
        // RG-756 : il n'a pas été placé dans la mise en forme.
        let is_cursor_placed = self.is_cursor_placed;
        self.replace_lines(start, removed, new, None, after);
        self.is_cursor_placed = is_cursor_placed;
        if let Some(texts) = texts {
            self.file_text = Some(Arc::clone(&texts[1]));
            self.history.add_file_texts(texts);
        }
    }

    /// Le même endroit dans ces lignes. Sur le titre d'un accordéon replié : sinon, il s'ouvrirait.
    fn shown_in(&self, lines: &Lines, place: Place) -> Place {
        let text = NoteText::new(lines.clone());
        let place = text.nearest(place);
        match visible_lines::shown_instead(text.lines(), place.line) {
            Some(line) => Place::new(line, text.line(line).text().len()),
            None => place,
        }
    }
}

/// Ce que le source ne dit pas d'un bloc de code ne change pas : s'il est affiché en entier (RG-671) et,
/// pour un fichier Markdown, ses autres choix (RG-673, RG-676).
fn is_same(old: &Arc<Line>, new: &Arc<Line>, is_markdown: bool) -> bool {
    if old == new {
        return true;
    }
    let LineKind::Code(code) = old.kind() else {
        return false;
    };
    let mut code = code.clone();
    code.is_expanded = false;
    if is_markdown {
        (code.height, code.reduces) = (None, false);
    }
    Line::clone(old).with(LineKind::Code(code), old.level()) == **new
}
