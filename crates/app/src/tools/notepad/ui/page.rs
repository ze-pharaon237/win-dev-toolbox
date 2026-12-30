//! La page de l'outil : la barre de mise en forme, la note, puis la barre du bas. Elle ne fait que
//! placer les éléments.

use eframe::egui::{Rect, Ui, UiBuilder, pos2};

use super::{actions::Action, formatting_bar, note_messages, state_bar};
use crate::tools::notepad::{NotepadTool, texts::Texts};

impl NotepadTool {
    pub(in crate::tools::notepad) fn show(&mut self, ui: &mut Ui, texts: &Texts) -> Vec<Action> {
        let mut actions = Vec::new();
        let Some(note) = &mut self.note else {
            ui.weak(&texts.opening);
            return actions;
        };
        let here = note.editing.style_here();
        formatting_bar::show(ui, texts, here, &self.settings, &mut actions);
        note_messages::show(ui, texts, note.problem, &note.keeping, &mut actions);

        let area = ui.available_rect_before_wrap();
        ui.advance_cursor_after_rect(area);
        let bottom = Rect::from_min_max(
            pos2(area.left(), area.bottom() - state_bar::HEIGHT),
            area.max,
        );
        let spacing = ui.spacing().item_spacing.y;
        let field = Rect::from_min_max(area.min, pos2(area.right(), bottom.top() - spacing));
        note.editor
            .show(ui, field, &mut note.editing, &mut self.copied, texts);
        ui.scope_builder(UiBuilder::new().max_rect(bottom), |ui| {
            let characters = note.editing.text().characters();
            state_bar::show(ui, texts, note.keeping.state(), characters);
        });
        actions
    }
}
