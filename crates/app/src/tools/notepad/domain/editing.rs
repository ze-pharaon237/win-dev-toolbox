//! La note en cours de modification : son texte, la sélection et l'historique (F-64, F-65).
//! Sans egui (RG-19). Toute modification passe par `replace_lines`, sauf replier et ouvrir (RG-412).

use std::sync::Arc;

use super::{
    history::{Group, History, Splice},
    line::Line,
    line_kind::LineKind,
    markdown,
    note_text::{Lines, NoteText, Place},
    outline,
    style::Style,
    visible_lines,
};

mod accordions;
mod code_blocks;
mod days;
mod formatting;
mod selecting;
mod structure;

pub use accordions::Direction;

#[cfg(test)]
#[path = "editing_test.rs"]
mod editing_test;

/// Du point de départ au curseur, dans un sens ou dans l'autre.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Selection {
    pub anchor: Place,
    pub cursor: Place,
}

impl Selection {
    pub fn at(place: Place) -> Self {
        Self {
            anchor: place,
            cursor: place,
        }
    }

    pub fn start(self) -> Place {
        self.anchor.min(self.cursor)
    }

    pub fn end(self) -> Place {
        self.anchor.max(self.cursor)
    }

    pub fn is_empty(self) -> bool {
        self.anchor == self.cursor
    }
}

/// Jusqu'où va un effacement ou un déplacement du curseur.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reach {
    PreviousLetter,
    NextLetter,
    PreviousWord,
    NextWord,
}

pub struct Editing {
    text: NoteText,
    selection: Selection,
    /// RG-329 : choisie sans sélection, pour ce que je tape ensuite.
    typing_style: Option<Style>,
    history: History,
    /// Ce que l'affichage n'a pas encore vu.
    splices: Vec<Splice>,
    /// Change à chaque modification.
    revision: u64,
    /// RG-345 : un bloc de code agrandi. Toutes ses lignes restent du code.
    is_code_only: bool,
}

impl Editing {
    pub fn new(lines: Lines) -> Self {
        Self {
            text: NoteText::new(lines),
            selection: Selection::default(),
            typing_style: None,
            history: History::default(),
            splices: Vec::new(),
            revision: 0,
            is_code_only: false,
        }
    }

    /// RG-420 : la note quitte la mémoire, mais pas son historique.
    pub fn into_history(self) -> History {
        self.history
    }

    /// `history` : celui du même texte, avant qu'il ne quitte la mémoire.
    pub fn with_history(self, history: History) -> Self {
        Self { history, ..self }
    }

    pub fn text(&self) -> &NoteText {
        &self.text
    }

    pub fn selection(&self) -> Selection {
        self.selection
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn take_splices(&mut self) -> Vec<Splice> {
        std::mem::take(&mut self.splices)
    }

    // --- Modifier le texte ---

    /// Des caractères tapés, qui remplacent la sélection. RG-390 : une marque fermée met en forme.
    pub fn type_text(&mut self, typed: &str) {
        // Un clavier peut donner deux caractères d'un coup, comme « ~~ » avec une touche morte.
        for letter in typed.chars().filter(|letter| !letter.is_control()) {
            let style = self.style_here();
            let line = Line::styled(letter.encode_utf8(&mut [0; 4]), style);
            self.replace_selection(vec![Arc::new(line)], Some(Group::Typing));
            self.typing_style = Some(style);
            self.convert_markdown();
        }
    }

    /// Une action à part : `Ctrl` + `Z` rend les caractères tapés.
    fn convert_markdown(&mut self) {
        let Place { line, at } = self.selection.cursor;
        let Some(conversion) = markdown::convert(self.text.line(line), at) else {
            return;
        };
        let after = Selection::at(Place::new(line, conversion.at));
        self.replace_lines(line, 1, vec![Arc::new(conversion.line)], None, after);
        self.typing_style = Some(conversion.style);
    }

    /// RG-327, RG-328 : `lines` arrive avec sa propre mise en forme, ou sans aucune.
    pub fn paste(&mut self, mut lines: Lines) {
        let (mut first, rest) = self.around_selection();
        if first.kind().is_code() {
            let kind = first.kind().next();
            for line in &mut lines {
                *line = Arc::new(Line::plain(line.text()).with(kind.clone(), first.level()));
            }
        } else if lines.len() > 1 {
            let is_empty = first.text().is_empty() && rest.text().is_empty();
            if is_empty && *first.kind() == LineKind::Text {
                // La première ligne collée garde son type.
                let by = i16::from(first.level()) - i16::from(lines[0].level());
                lines = outline::shifted(&lines, by);
                first = Line::empty(lines[0].kind().clone(), lines[0].level());
            } else {
                if lines[0].kind().is_code() {
                    lines.insert(0, Arc::default());
                }
                let level = self.level_below(self.selection.start().line);
                let highest = lines[1..].iter().map(|line| line.level()).min();
                let by = i16::from(level) - i16::from(highest.unwrap_or_default());
                lines = outline::shifted(&lines, by);
            }
            // Ce qui suivait le curseur n'entre pas dans un bloc de code.
            if lines.last().is_some_and(|last| last.kind().is_code()) && !rest.text().is_empty() {
                let level = lines[lines.len() - 1].level();
                lines.push(Arc::new(Line::empty(LineKind::Text, level)));
            }
        }
        self.replace_around(first, &rest, lines, None);
    }

    /// `Retour arrière` et `Suppr`.
    pub fn erase(&mut self, reach: Reach) {
        let mut group = None;
        if self.selection.is_empty() {
            let cursor = self.selection.cursor;
            let is_backward = matches!(reach, Reach::PreviousLetter | Reach::PreviousWord);
            if is_backward && cursor.at == 0 && self.leaves_kind(cursor.line) {
                return;
            }
            let reached = self.reached(reach);
            if reached == cursor || (reached.line != cursor.line && !self.can_join(reached.line)) {
                return;
            }
            // Le groupe se referme si le curseur a bougé entre-temps.
            group = Some(Group::Erasing);
            self.selection.anchor = reached;
        }
        self.erase_selection(group);
    }

    /// RG-407, RG-410 : `Retour arrière` au début d'une ligne qui n'est pas un texte. Rend faux s'il doit
    /// la joindre à celle du dessus.
    fn leaves_kind(&mut self, line: usize) -> bool {
        let lines = self.text.lines();
        let kind = lines[line].kind();
        if *kind == LineKind::Text {
            return false;
        }
        if kind.is_code() {
            if !outline::starts_block(lines, line) {
                return false;
            }
            let is_empty = lines[line].text().is_empty();
            if !is_empty || outline::block_end(lines, line) > line + 1 || self.is_code_only {
                return true;
            }
        }
        self.set_kind(line, LineKind::Text);
        true
    }

    /// Peut-on joindre la ligne du curseur et sa voisine `other` ? RG-338 : ce qui est caché s'ouvre
    /// d'abord. Du code ne se mélange pas à du texte.
    fn can_join(&mut self, other: usize) -> bool {
        let line = self.selection.cursor.line;
        let (upper, lower) = (line.min(other), line.max(other));
        let lines = self.text.lines();
        for edge in [upper, lower] {
            let is_closed = lines[edge].kind().is_closed();
            let is_cut =
                edge == upper && !self.is_code_only && visible_lines::hides_content(lines, edge);
            if is_closed || is_cut {
                self.open_line(edge);
                return false;
            }
        }
        let (upper, lower) = (&lines[upper], &lines[lower]);
        upper.kind().is_code() == lower.kind().is_code()
            || upper.text().is_empty()
            || lower.text().is_empty()
    }

    fn erase_selection(&mut self, group: Option<Group>) {
        if self.selection.is_empty() {
            return;
        }
        let (start, end) = self.covered();
        if start.line < end.line && start.at == 0 && end.at == 0 {
            // Des lignes entières : celle qui suit garde son type.
            let kept = vec![Arc::clone(self.text.line(end.line))];
            let removed = end.line - start.line + 1;
            self.replace_lines(start.line, removed, kept, group, Selection::at(start));
            return;
        }
        let (first, rest) = self.around_selection();
        self.replace_around(first, &rest, vec![Arc::default()], group);
    }

    /// Ce que « Couper » enlève.
    pub fn cut(&mut self) -> Lines {
        let cut = self.selected_lines();
        self.erase_selection(None);
        cut
    }

    pub fn selected_lines(&self) -> Lines {
        let (start, end) = self.covered();
        self.text.slice(start, end)
    }

    /// La sélection, avec le contenu caché qu'elle couvre (RG-338, RG-411).
    fn covered(&self) -> (Place, Place) {
        let (start, end) = (self.selection.start(), self.selection.end());
        let last = self.text.line(end.line);
        let is_covered = start.line < end.line && end.at == last.text().len();
        if !is_covered || !last.kind().is_closed() {
            return (start, end);
        }
        let line = outline::element(self.text.lines(), end.line).end - 1;
        let at = self.text.line(line).text().len();
        (start, Place::new(line, at))
    }

    /// Ce qui reste des lignes sélectionnées, avant puis après la sélection.
    fn around_selection(&self) -> (Line, Line) {
        let (start, end) = self.covered();
        let first = self.text.line(start.line);
        let last = self.text.line(end.line);
        let rest = last.slice(end.at..last.text().len());
        let first_part = first.slice(0..start.at);
        let is_whole = start.line < end.line && start.at == 0 && end.at == last.text().len();
        let is_code = first.kind().is_code() && last.kind().is_code();
        if is_whole && !is_code {
            // Rien ne reste de ces lignes, pas même leur type.
            return (first_part.with(LineKind::Text, first.level()), rest);
        }
        (first_part, rest)
    }

    fn replace_selection(&mut self, new: Lines, group: Option<Group>) {
        let (first, rest) = self.around_selection();
        self.replace_around(first, &rest, new, group);
    }

    /// Remplace la sélection. `first` et `rest` viennent de `around_selection`.
    fn replace_around(
        &mut self,
        mut first: Line,
        rest: &Line,
        mut new: Lines,
        group: Option<Group>,
    ) {
        let (start, end) = self.covered();
        let count = new.len();
        let cursor = if let [only] = &mut new[..] {
            first.append(only);
            let at = first.text().len();
            first.append(rest);
            *only = Arc::new(first);
            Place::new(start.line, at)
        } else {
            first.append(&new[0]);
            new[0] = Arc::new(first);
            let mut end = (*new[count - 1]).clone();
            let at = end.text().len();
            end.append(rest);
            new[count - 1] = Arc::new(end);
            Place::new(start.line + count - 1, at)
        };
        let removed = end.line - start.line + 1;
        self.replace_lines(start.line, removed, new, group, Selection::at(cursor));
    }

    /// `after` : la nouvelle sélection.
    fn replace_lines(
        &mut self,
        start: usize,
        mut removed: usize,
        mut new: Lines,
        group: Option<Group>,
        after: Selection,
    ) {
        let lines = self.text.lines();
        if new.is_empty() && removed == lines.len() {
            new.push(Arc::default());
        }
        // RG-333 : chaque ligne a un conteneur, dans `new` comme juste après.
        let above = start.checked_sub(1).map(|above| &*lines[above]);
        outline::settle(above, &mut new);
        let last = new.last().map(|last| &**last).or(above);
        let below = &lines[start + removed..];
        let orphans = outline::orphans(last, below);
        if orphans > 0 {
            let mut moved = below[..orphans].to_vec();
            outline::settle(last, &mut moved);
            removed += orphans;
            new.extend(moved);
        }

        let added = new.len();
        let old = self.text.splice(start, removed, new);
        // Un effacement élargit la sélection : à l'annulation, seul le curseur d'avant compte.
        let before = match group {
            Some(Group::Erasing) => Selection::at(self.selection.cursor),
            _ => self.selection,
        };
        self.history
            .record(start, old, added, group, [before, after]);
        self.selection = after;
        self.typing_style = None;
        self.changed(Splice {
            start,
            removed,
            added,
        });
        self.show_cursor();
    }

    fn changed(&mut self, splice: Splice) {
        self.splices.push(splice);
        self.revision += 1;
    }

    // --- Annuler et rétablir (RG-325) ---

    pub fn undo(&mut self) {
        let change = self.history.undo(&mut self.text);
        self.follow_history(change);
    }

    pub fn redo(&mut self) {
        let change = self.history.redo(&mut self.text);
        self.follow_history(change);
    }

    fn follow_history(&mut self, change: Option<(Splice, Selection)>) {
        if let Some((splice, selection)) = change {
            self.selection = selection;
            self.typing_style = None;
            self.changed(splice);
            self.show_cursor();
        }
    }
}
