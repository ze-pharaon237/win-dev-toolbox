//! Annuler et rétablir (RG-325, RG-326, RG-402). Sans egui (RG-19).
//! Chaque action retient les lignes d'avant, jamais toute la note.

use std::{collections::VecDeque, mem, sync::Arc};

use super::Selection;
use crate::tools::notepad::domain::text::note_text::{Lines, NoteText};

/// RG-326
pub const LIMIT: usize = 10 * 1024 * 1024;

/// Des modifications qui se suivent et comptent pour une seule action (RG-325).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Typing,
    Erasing,
    /// RG-345 : tout ce qui change dans un bloc agrandi.
    Enlarged,
}

/// Une action, à défaire ou à refaire.
struct Step {
    /// Les lignes concernées, telles qu'elles sont maintenant dans la note.
    start: usize,
    count: usize,
    /// Ce qui les remplacera.
    other: Lines,
    selection_before: Selection,
    selection_after: Selection,
    /// RG-466 : le texte du fichier Markdown avant et après, si l'action vient du source.
    file_texts: Option<[Arc<str>; 2]>,
    memory: usize,
}

impl Step {
    fn measure(&mut self) {
        let texts = self.file_texts.iter().flatten();
        self.memory = memory(&self.other) + texts.map(|text| text.len()).sum::<usize>();
    }
}

/// Ce qu'annuler ou rétablir vient de changer.
pub struct Change {
    pub splice: Splice,
    pub selection: Selection,
    pub file_text: Option<Arc<str>>,
}

/// Des lignes ont été remplacées. L'affichage en a besoin pour ne pas tout remettre en page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Splice {
    pub start: usize,
    pub removed: usize,
    pub added: usize,
}

#[derive(Default)]
pub struct History {
    /// Les plus anciennes devant.
    undo: VecDeque<Step>,
    redo: Vec<Step>,
    memory: usize,
    /// Le groupe que la prochaine modification peut prolonger.
    open: Option<Group>,
}

impl History {
    /// `old` : les lignes qui viennent d'être remplacées par `added` autres, à partir de `start`.
    pub fn record(
        &mut self,
        start: usize,
        old: Lines,
        added: usize,
        group: Option<Group>,
        [before, after]: [Selection; 2],
    ) {
        let removed = old.len();
        self.memory -= self.redo.drain(..).map(|step| step.memory).sum::<usize>();
        let continues = group.is_some() && group == self.open;
        self.open = group;
        if continues
            && let Some(last) = self.undo.back_mut()
            && last.selection_after == before
            && last.start == start
            && last.count == removed
        {
            last.count = added;
            last.selection_after = after;
            return;
        }
        let memory = memory(&old);
        self.memory += memory;
        self.undo.push_back(Step {
            start,
            count: added,
            other: old,
            selection_before: before,
            selection_after: after,
            file_texts: None,
            memory,
        });
        self.trim(1);
    }

    /// RG-466 : l'action qui vient d'être retenue a aussi changé le texte du fichier.
    pub fn add_file_texts(&mut self, texts: [Arc<str>; 2]) {
        if let Some(last) = self.undo.back_mut() {
            self.memory -= last.memory;
            last.file_texts = Some(texts);
            last.measure();
            self.memory += last.memory;
            self.trim(1);
        }
    }

    /// Un clic ou une flèche : la frappe suivante sera une autre action.
    pub fn close_group(&mut self) {
        self.open = None;
    }

    pub fn undo(&mut self, text: &mut NoteText) -> Option<Change> {
        let mut step = self.undo.pop_back()?;
        let change = Change {
            splice: self.swap(&mut step, text),
            selection: step.selection_before,
            file_text: step.file_texts.as_ref().map(|[before, _]| before.clone()),
        };
        self.redo.push(step);
        self.trim(0);
        Some(change)
    }

    pub fn redo(&mut self, text: &mut NoteText) -> Option<Change> {
        let mut step = self.redo.pop()?;
        let change = Change {
            splice: self.swap(&mut step, text),
            selection: step.selection_after,
            file_text: step.file_texts.as_ref().map(|[_, after]| after.clone()),
        };
        self.undo.push_back(step);
        self.trim(1);
        Some(change)
    }

    /// Échange les lignes de l'action avec celles de la note.
    fn swap(&mut self, step: &mut Step, text: &mut NoteText) -> Splice {
        self.open = None;
        let added = step.other.len();
        let removed = mem::replace(&mut step.count, added);
        step.other = text.splice(step.start, removed, mem::take(&mut step.other));
        self.memory -= step.memory;
        step.measure();
        self.memory += step.memory;
        Splice {
            start: step.start,
            removed,
            added,
        }
    }

    /// RG-326 : les plus anciennes d'abord. RG-402 : il en reste au moins `kept`.
    fn trim(&mut self, kept: usize) {
        while self.memory > LIMIT && self.undo.len() > kept {
            if let Some(oldest) = self.undo.pop_front() {
                self.memory -= oldest.memory;
            }
        }
    }

    #[cfg(test)]
    pub fn memory(&self) -> usize {
        self.memory
    }

    /// RG-621 : ce que l'historique occupe, à peu près. 0 s'il n'y a rien à annuler ni à rétablir.
    pub fn occupied(&self) -> usize {
        self.memory + (self.undo.len() + self.redo.len()) * size_of::<Step>()
    }
}

fn memory(lines: &Lines) -> usize {
    lines.iter().map(|line| line.memory()).sum()
}
