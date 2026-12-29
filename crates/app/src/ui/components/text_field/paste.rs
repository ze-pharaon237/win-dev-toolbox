//! Le contrôle d'un texte collé dans un champ (RG-100, RG-113, RG-125).

use std::ops::Range;

use eframe::egui::{Event, Id, TextEdit, Ui};

use super::{Access, EDIT_LIMIT, Options, TextField};

#[cfg(test)]
#[path = "paste_test.rs"]
mod paste_test;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Paste {
    None,
    /// Le champ d'egui l'insère lui-même : `Ctrl` + `Z` l'annule.
    LeftToEditor,
    Applied,
}

impl TextField {
    /// Un collage est contrôlé avant d'atteindre le champ : un texte trop gros n'est jamais mis en
    /// page, même une fois.
    pub(super) fn take_paste(
        &mut self,
        ui: &Ui,
        options: &Options<'_>,
        is_read_only: bool,
    ) -> Paste {
        let has_focus = ui.memory(|memory| memory.has_focus(options.id));
        if !has_focus || options.access == Access::ReadOnly {
            return Paste::None;
        }
        let pasted = ui.input(|input| {
            input.events.iter().find_map(|event| match event {
                Event::Paste(text) => Some(text.clone()),
                _ => None,
            })
        });
        let Some(pasted) = pasted.filter(|text| !text.is_empty()) else {
            return Paste::None;
        };
        // En lecture seule, le texte collé remplace tout. RG-158 : un contenu créé seul aussi.
        let replaces_all = is_read_only || self.is_placeholder;
        let replaced = if replaces_all {
            0..self.text.len()
        } else {
            self.selection(ui, options.id)
        };
        let was_replaced = replaced == (0..self.text.len());
        let size = self.text.len() - replaced.len() + pasted.len();
        let is_too_long = size > options.limit;
        if !is_too_long {
            self.was_replaced = was_replaced;
            let is_wanted = options.keeps_previous && was_replaced && !self.is_blank();
            self.previous = is_wanted.then(|| self.text.clone());
        }
        // Un texte qui devient gros passe en lecture seule sans avoir été mis en page.
        let stays_editable = size <= EDIT_LIMIT || self.is_locked == Some(false);
        if !is_too_long && !replaces_all && stays_editable {
            return Paste::LeftToEditor;
        }
        ui.input_mut(|input| {
            input
                .events
                .retain(|event| !matches!(event, Event::Paste(_)));
        });
        self.too_long = is_too_long;
        if is_too_long {
            return Paste::None;
        }
        self.text.replace_range(replaced, &pasted);
        self.touch();
        Paste::Applied
    }

    /// La sélection, en octets.
    fn selection(&self, ui: &Ui, id: Id) -> Range<usize> {
        let range = TextEdit::load_state(ui.ctx(), id)
            .and_then(|state| state.cursor.char_range())
            .unwrap_or_default()
            .as_sorted_char_range();
        byte_of(&self.text, range.start.0)..byte_of(&self.text, range.end.0)
    }
}

/// La place en octets d'un caractère, ou la fin du texte.
fn byte_of(text: &str, letter: usize) -> usize {
    text.char_indices()
        .nth(letter)
        .map_or(text.len(), |(at, _)| at)
}
