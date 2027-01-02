//! La sélection et le curseur (RG-324). Ce qui est caché ne reçoit jamais le curseur, sauf avec
//! « Tout sélectionner ».

use super::{Editing, Reach, Selection};
use crate::{
    core::letters,
    tools::notepad::domain::text::{note_text::Place, visible_lines},
};

impl Editing {
    pub fn select(&mut self, selection: Selection) {
        self.is_cursor_placed = true;
        self.keep_visible(selection);
    }

    /// RG-355 : là où était le curseur à la dernière ouverture. RG-756 : personne ne l'a encore placé.
    pub fn restore_cursor(&mut self, cursor: Place) {
        self.keep_visible(Selection::at(cursor));
    }

    /// La sélection, hors de ce qui est caché.
    pub(super) fn keep_visible(&mut self, selection: Selection) {
        let selection = Selection {
            anchor: self.visible(selection.anchor),
            cursor: self.visible(selection.cursor),
        };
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

    /// Le contenu caché aussi (RG-338) : le curseur peut donc être sur une ligne cachée.
    pub fn select_all(&mut self) {
        self.selection = Selection {
            anchor: Place::default(),
            cursor: self.text.end(),
        };
        self.is_cursor_placed = true;
        self.typing_style = None;
        self.history.close_group();
    }

    /// La ligne visible à la place d'une ligne cachée. RG-345 : un bloc agrandi ne cache rien.
    pub(super) fn shown_instead(&self, line: usize) -> Option<usize> {
        if self.is_code_only {
            return None;
        }
        visible_lines::shown_instead(self.text.lines(), line)
    }

    /// Le bout du titre replié, pour un endroit qu'il cache.
    pub(super) fn visible(&self, place: Place) -> Place {
        match self.shown_instead(place.line) {
            Some(line) => Place::new(line, self.text.line(line).text().len()),
            None => place,
        }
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
            let next = if self.is_code_only {
                Some(line + 1).filter(|next| *next < self.text.lines().len())
            } else {
                visible_lines::next(self.text.lines(), line)
            };
            return match next {
                Some(line) => Place::new(line, 0),
                None => self.selection.cursor,
            };
        }
        if !is_forward && at == 0 {
            let above = line.checked_sub(1);
            let above = above.map(|above| self.shown_instead(above).unwrap_or(above));
            return match above {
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
}
