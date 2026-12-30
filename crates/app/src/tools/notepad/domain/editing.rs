//! La note en cours de modification : son texte, la sélection et l'historique (F-64, F-65).
//! Sans egui (RG-19). Toute modification passe par `replace_lines`.

use std::sync::Arc;

use super::{
    history::{Group, History, Splice},
    letters,
    line::Line,
    markdown,
    note_text::{Lines, NoteText, Place},
    style::{Formatting, Style},
};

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
        }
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

    // --- Sélection (RG-324) ---

    pub fn select(&mut self, selection: Selection) {
        if self.selection != selection {
            self.selection = selection;
            self.typing_style = None;
        }
        self.history.close_group();
    }

    /// `extends` : avec `Maj`, ou en tirant la souris.
    pub fn move_to(&mut self, cursor: Place, extends: bool) {
        let anchor = if extends {
            self.selection.anchor
        } else {
            cursor
        };
        self.select(Selection { anchor, cursor });
    }

    pub fn select_all(&mut self) {
        self.select(Selection {
            anchor: Place::default(),
            cursor: self.text.end(),
        });
    }

    pub fn select_word(&mut self, place: Place) {
        let word = letters::word_around(self.text.line(place.line).text(), place.at);
        self.select(Selection {
            anchor: Place::new(place.line, word.start),
            cursor: Place::new(place.line, word.end),
        });
    }

    pub fn select_line(&mut self, line: usize) {
        self.select(Selection {
            anchor: Place::new(line, 0),
            cursor: Place::new(line, self.text.line(line).text().len()),
        });
    }

    /// L'endroit atteint depuis le curseur, d'une ligne à l'autre.
    pub fn reached(&self, reach: Reach) -> Place {
        let Place { line, at } = self.selection.cursor;
        let text = self.text.line(line).text();
        let is_forward = matches!(reach, Reach::NextLetter | Reach::NextWord);
        if is_forward && at == text.len() {
            return if line + 1 < self.text.lines().len() {
                Place::new(line + 1, 0)
            } else {
                self.selection.cursor
            };
        }
        if !is_forward && at == 0 {
            return match line.checked_sub(1) {
                Some(line) => Place::new(line, self.text.line(line).text().len()),
                None => self.selection.cursor,
            };
        }
        let at = match reach {
            Reach::PreviousLetter => letters::previous(text, at),
            Reach::NextLetter => letters::next(text, at),
            Reach::PreviousWord => letters::previous_word(text, at),
            Reach::NextWord => letters::next_word(text, at),
        };
        Place::new(line, at)
    }

    /// Une flèche, à gauche ou à droite. Sans `Maj`, une sélection se referme d'abord de ce côté.
    pub fn step(&mut self, reach: Reach, extends: bool) {
        let place = match reach {
            Reach::PreviousLetter if !extends && !self.selection.is_empty() => {
                self.selection.start()
            }
            Reach::NextLetter if !extends && !self.selection.is_empty() => self.selection.end(),
            _ => self.reached(reach),
        };
        self.move_to(place, extends);
    }

    // --- Mise en forme (RG-329, RG-332) ---

    /// Celle de l'endroit où est le curseur, ou du début de la sélection.
    pub fn style_here(&self) -> Style {
        let Place { line, at } = self.selection.start();
        let line = self.text.line(line);
        if self.selection.is_empty() {
            self.typing_style.unwrap_or_else(|| line.style_before(at))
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
                let mut runs = self.text.line(line).runs_in(range);
                runs.all(|(_, style)| formatting.is_in(style))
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
            self.typing_style = Some(change(self.style_here()));
            return;
        }
        let new = self.selected_parts().map(|(index, range)| {
            let line = self.text.line(index);
            let restyled = line.restyled(range, &change);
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
    fn selected_parts(&self) -> impl Iterator<Item = (usize, std::ops::Range<usize>)> + '_ {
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

    /// RG-403 : la nouvelle ligne est sans mise en forme.
    pub fn start_line(&mut self) {
        self.replace_selection(vec![Arc::default(), Arc::default()], None);
        self.typing_style = Some(Style::default());
    }

    /// RG-327, RG-328 : `lines` arrive avec sa propre mise en forme, ou sans aucune.
    pub fn paste(&mut self, lines: Lines) {
        self.replace_selection(lines, None);
    }

    /// `Retour arrière` et `Suppr`.
    pub fn erase(&mut self, reach: Reach) {
        let mut group = None;
        if self.selection.is_empty() {
            let reached = self.reached(reach);
            if reached == self.selection.cursor {
                return;
            }
            // Le groupe se referme si le curseur a bougé entre-temps.
            group = Some(Group::Erasing);
            self.selection.anchor = reached;
        }
        self.erase_selection(group);
    }

    fn erase_selection(&mut self, group: Option<Group>) {
        if !self.selection.is_empty() {
            self.replace_selection(vec![Arc::default()], group);
        }
    }

    /// Ce que « Couper » enlève.
    pub fn cut(&mut self) -> Lines {
        let cut = self.selected_lines();
        self.erase_selection(None);
        cut
    }

    pub fn selected_lines(&self) -> Lines {
        self.text
            .slice(self.selection.start(), self.selection.end())
    }

    fn replace_selection(&mut self, mut new: Lines, group: Option<Group>) {
        let (start, end) = (self.selection.start(), self.selection.end());
        let mut first = self.text.line(start.line).slice(0..start.at);
        let last = self.text.line(end.line);
        let rest = last.slice(end.at..last.text().len());
        let count = new.len();
        let cursor = if let [only] = &mut new[..] {
            first.append(only);
            let at = first.text().len();
            first.append(&rest);
            *only = Arc::new(first);
            Place::new(start.line, at)
        } else {
            first.append(&new[0]);
            new[0] = Arc::new(first);
            let mut end = (*new[count - 1]).clone();
            let at = end.text().len();
            end.append(&rest);
            new[count - 1] = Arc::new(end);
            Place::new(start.line + count - 1, at)
        };
        let removed = end.line - start.line + 1;
        self.replace_lines(start.line, removed, new, group, Selection::at(cursor));
    }

    fn replace_lines(
        &mut self,
        start: usize,
        removed: usize,
        new: Lines,
        group: Option<Group>,
        after: Selection,
    ) {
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
        }
    }
}
