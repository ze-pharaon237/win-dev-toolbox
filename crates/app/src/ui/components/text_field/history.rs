//! `Ctrl` + `Z` et `Ctrl` + `Y` d'un champ (RG-629). Une action ne retient que le morceau qu'elle a changé,
//! et non une copie du texte entier.

use std::{collections::VecDeque, ops::Range};

use super::{rows::Changed, selection::Selection};

#[cfg(test)]
#[path = "history_test.rs"]
mod history_test;

/// RG-629 : les actions les plus anciennes partent d'abord. La dernière reste, quelle que soit sa taille.
pub const LIMIT: usize = 10 * 1024 * 1024;
/// En secondes : une pause plus longue commence une autre action.
const PAUSE: f64 = 1.0;
/// Sans aucune pause, une autre action commence quand même.
const LONGEST: f64 = 30.0;

/// Un morceau du texte a été remplacé. Les places sont en octets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edit {
    pub start: usize,
    /// La longueur du nouveau morceau, qui est dans le texte.
    pub added: usize,
    /// L'ancien morceau.
    pub removed: String,
}

impl Edit {
    /// Ce qui diffère entre deux textes, sans le début et la fin qu'ils ont en commun.
    pub fn between(old: &str, new: &str) -> Self {
        let pairs = old.chars().zip(new.chars());
        let same = pairs.take_while(|(old, new)| old == new);
        let start = same.map(|(letter, _)| letter.len_utf8()).sum();
        let (old, new) = (&old[start..], &new[start..]);
        let pairs = old.chars().rev().zip(new.chars().rev());
        let same = pairs.take_while(|(old, new)| old == new);
        let end: usize = same.map(|(letter, _)| letter.len_utf8()).sum();
        Self {
            start,
            added: new.len() - end,
            removed: old[..old.len() - end].to_owned(),
        }
    }

    /// Ce que les rangées ont besoin de savoir.
    pub fn changed(&self) -> Changed {
        Changed {
            start: self.start,
            removed: self.removed.len(),
            added: self.added,
        }
    }

    fn end(&self) -> usize {
        self.start + self.added
    }

    fn touches(&self, next: &Self) -> bool {
        next.start <= self.end() && self.start <= next.start + next.removed.len()
    }

    /// Les deux n'en font plus qu'une. `next` a été faite juste après, au même endroit.
    fn absorb(&mut self, next: Self) {
        let next_end = next.start + next.removed.len();
        let before = self.start.saturating_sub(next.start);
        let after = next_end.saturating_sub(self.end());
        let end = self.end().max(next_end) - next.removed.len() + next.added;
        self.start = self.start.min(next.start);
        self.added = end - self.start;
        self.removed.insert_str(0, &next.removed[..before]);
        self.removed
            .push_str(&next.removed[next.removed.len() - after..]);
    }

    /// S'étend jusqu'à `other`. `text` : le texte juste après cette modification.
    fn reach(&mut self, other: &Range<usize>, text: &str) {
        if other.end < self.start {
            self.removed.insert_str(0, &text[other.end..self.start]);
            self.added += self.start - other.end;
            self.start = other.end;
        } else if other.start > self.end() {
            self.removed.push_str(&text[self.end()..other.start]);
            self.added = other.start - self.start;
        }
    }
}

struct Step {
    edit: Edit,
    /// La sélection avant et après.
    selections: [Selection; 2],
}

impl Step {
    fn memory(&self) -> usize {
        size_of::<Self>() + self.edit.removed.len()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Undo,
    Redo,
}

#[derive(Default)]
pub struct History {
    /// Les plus anciennes devant.
    undo: VecDeque<Step>,
    redo: Vec<Step>,
    /// Rien ne s'annule avant que le clavier soit entré dans le champ.
    is_started: bool,
    /// Ce que l'outil a écrit lui-même depuis la dernière image où le champ avait le clavier : une seule
    /// action, même après cent calculs.
    outside: Option<Edit>,
    /// Le début de la dernière action et son dernier changement, si la suite peut la prolonger.
    open: Option<[f64; 2]>,
}

impl History {
    /// En octets. 0 s'il n'y a rien à annuler ni à rétablir.
    pub fn memory(&self) -> usize {
        let steps = self.undo.iter().chain(&self.redo);
        let outside = self.outside.as_ref().map_or(0, |edit| edit.removed.len());
        steps.map(Step::memory).sum::<usize>() + outside
    }

    /// L'outil a changé le texte. `old` : celui d'avant.
    pub fn changed_outside(&mut self, edit: Edit, old: &str) {
        if !self.is_started {
            return;
        }
        match &mut self.outside {
            Some(outside) => {
                outside.reach(&(edit.start..edit.start + edit.removed.len()), old);
                outside.absorb(edit);
            }
            None => self.outside = Some(edit),
        }
    }

    /// Le champ a le clavier : ce que l'outil a écrit devient une action.
    pub fn start(&mut self, selection: Selection, now: f64) {
        self.is_started = true;
        if let Some(edit) = self.outside.take() {
            self.record(edit, [selection; 2], now);
        }
    }

    pub fn record(&mut self, edit: Edit, selections: [Selection; 2], now: f64) {
        if edit.added == 0 && edit.removed.is_empty() {
            return;
        }
        self.redo.clear();
        let open = self
            .open
            .filter(|[start, last]| now - last < PAUSE && now - start < LONGEST);
        self.open = Some([open.map_or(now, |[start, _]| start), now]);
        match self.undo.back_mut() {
            Some(last) if open.is_some() && last.edit.touches(&edit) => {
                last.edit.absorb(edit);
                last.selections[1] = selections[1];
            }
            _ => self.undo.push_back(Step { edit, selections }),
        }
        self.trim(1);
    }

    /// Rend la sélection à remettre et ce qui a changé, ou rien s'il n'y a rien à faire.
    pub fn go(&mut self, way: Way, text: &mut String) -> Option<(Selection, Changed)> {
        let mut step = match way {
            Way::Undo => self.undo.pop_back(),
            Way::Redo => self.redo.pop(),
        }?;
        self.open = None;
        let edit = &mut step.edit;
        let place = edit.start..edit.end();
        let now_there = text[place.clone()].to_owned();
        text.replace_range(place, &edit.removed);
        let changed = Changed {
            start: edit.start,
            removed: now_there.len(),
            added: edit.removed.len(),
        };
        edit.added = edit.removed.len();
        edit.removed = now_there;
        let [before, after] = step.selections;
        match way {
            Way::Undo => self.redo.push(step),
            Way::Redo => self.undo.push_back(step),
        }
        let selection = match way {
            Way::Undo => before,
            Way::Redo => after,
        };
        Some((selection, changed))
    }

    fn trim(&mut self, kept: usize) {
        let mut memory = self.memory();
        while memory > LIMIT && self.undo.len() > kept {
            memory -= self.undo.pop_front().map_or(0, |oldest| oldest.memory());
        }
    }
}
