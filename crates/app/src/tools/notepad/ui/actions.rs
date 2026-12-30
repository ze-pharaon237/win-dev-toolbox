//! Ce que je demande dans la page, et son effet.

use eframe::egui::Ui;

use crate::tools::notepad::{
    NotepadTool,
    domain::style::{Formatting, Highlight, TextColor},
};

pub enum Action {
    /// Met la mise en forme, ou l'enlève si elle y est déjà.
    Toggle(Formatting),
    Put(Formatting),
    /// RG-388 : le bouton refera ce choix.
    ChooseColor(TextColor),
    ChooseHighlight(Highlight),
    /// RG-358
    KeepMine,
    TakeFile,
}

impl NotepadTool {
    pub(in crate::tools::notepad) fn act(&mut self, ui: &Ui, action: Action) {
        let formatting = match action {
            Action::KeepMine => return self.keep_mine(ui.ctx()),
            Action::TakeFile => return self.take_file(ui.ctx()),
            Action::Toggle(formatting) => {
                if let Some(note) = &mut self.note {
                    note.editing.toggle(formatting);
                    note.editor.take_focus();
                }
                return;
            }
            Action::Put(formatting) => formatting,
            Action::ChooseColor(color) => {
                self.settings.last_color = color;
                Formatting::Color(Some(color))
            }
            Action::ChooseHighlight(highlight) => {
                self.settings.last_highlight = highlight;
                Formatting::Highlight(Some(highlight))
            }
        };
        if let Some(note) = &mut self.note {
            note.editing.put(formatting);
            note.editor.take_focus();
        }
    }
}
