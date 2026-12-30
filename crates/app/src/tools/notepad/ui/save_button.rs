//! « Enregistrer », à droite des onglets, sans enregistrement automatique (RG-450, RG-451, RG-456).

use eframe::egui::{Button, Context, Ui, WidgetInfo, accesskit::Role};
use egui_phosphor::regular as icons;

use super::{actions::Action, formatting_bar::LEAST_BUTTON};
use crate::tools::notepad::{NotepadTool, texts::Texts};

impl NotepadTool {
    pub(super) fn show_save_button(&self, ui: &mut Ui, texts: &Texts, actions: &mut Vec<Action>) {
        let Some(note) = self.note.as_ref().filter(|_| !self.is_trash_shown) else {
            return;
        };
        if !note.keeping.is_manual() {
            return;
        }
        let is_enabled = note.keeping.can_be_asked();
        let text = format!("{} {}", icons::FLOPPY_DISK, texts.save);
        let response = ui.add_enabled(is_enabled, Button::new(text).min_size(LEAST_BUTTON));
        response.widget_info(|| WidgetInfo::labeled(Role::Button, is_enabled, &texts.save));
        if response.on_hover_text(&texts.save_help).clicked() {
            actions.push(Action::Save);
        }
    }

    /// Tout de suite, même avec l'enregistrement automatique.
    pub(super) fn save_shown_note(&mut self, ctx: &Context) {
        // Ce qui vient d'être tapé, dans la même image.
        self.notice_changes(ctx.input(|input| input.time));
        if let Some(note) = &mut self.note {
            note.keeping.ask();
            note.editor.take_focus();
        }
        ctx.request_repaint();
    }
}
