//! Le nombre de caractères sélectionnés, pour la barre du bas (RG-586). Compter une sélection de plusieurs Mo
//! prend du temps : on attend qu'elle ne bouge plus, et on ne la compte qu'une fois.

use std::time::Duration;

use eframe::egui::Context;

use crate::tools::notepad::domain::editing::{Editing, Selection};

/// Sans changement depuis ce délai, en secondes, la sélection est arrêtée.
const DELAY: f64 = 0.3;

#[derive(Default)]
pub struct SelectedCount {
    /// La sélection, et la version du texte où elle est.
    seen: Option<(Selection, u64)>,
    changed_at: f64,
    count: Option<usize>,
}

impl SelectedCount {
    /// Rien sans sélection, ou tant qu'elle bouge.
    pub fn get(&mut self, ctx: &Context, editing: &Editing) -> Option<usize> {
        let selection = editing.selection();
        if selection.is_empty() {
            *self = Self::default();
            return None;
        }
        let now = ctx.input(|input| input.time);
        let seen = Some((selection, editing.revision()));
        if self.seen != seen {
            *self = Self {
                seen,
                changed_at: now,
                count: None,
            };
        }
        if self.count.is_none() {
            let left = self.changed_at + DELAY - now;
            if left > 0.0 {
                ctx.request_repaint_after(Duration::from_secs_f64(left));
            } else {
                let text = editing.text();
                self.count = Some(text.characters_between(selection.start(), selection.end()));
            }
        }
        self.count
    }
}
