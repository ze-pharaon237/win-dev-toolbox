//! « Enregistrer », dans la barre du haut, sans enregistrement automatique (RG-450, RG-451, RG-456).

use eframe::egui::{Button, Context, Ui, WidgetInfo, accesskit::Role};
use egui_phosphor::regular as icons;

use crate::tools::notepad::{
    NotepadTool,
    texts::Texts,
    ui::{
        actions::{Action, FileAction},
        formatting_bar::LEAST_BUTTON,
    },
};

impl NotepadTool {
    pub(in crate::tools::notepad::ui) fn show_save_button(
        &self,
        ui: &mut Ui,
        texts: &Texts,
        is_short: bool,
        actions: &mut Vec<Action>,
    ) {
        let Some(note) = self.note.as_ref().filter(|_| !self.panel.is_trash_shown) else {
            return;
        };
        if !note.keeping.is_manual() {
            return;
        }
        let is_enabled = note.keeping.can_be_asked();
        let text = if is_short {
            icons::FLOPPY_DISK.to_owned()
        } else {
            format!("{} {}", icons::FLOPPY_DISK, texts.common().save)
        };
        let response = ui.add_enabled(is_enabled, Button::new(text).min_size(LEAST_BUTTON));
        response
            .widget_info(|| WidgetInfo::labeled(Role::Button, is_enabled, &texts.common().save));
        if response.on_hover_text(&texts.save_help).clicked() {
            actions.push(Action::File(FileAction::Save));
        }
    }

    /// Tout de suite, même avec l'enregistrement automatique.
    pub(in crate::tools::notepad::ui) fn save_shown_note(&mut self, ctx: &Context) {
        // Ce qui vient d'être tapé, dans la même image.
        self.notice_changes(ctx.input(|input| input.time));
        if let Some(note) = &mut self.note {
            note.keeping.ask();
            note.take_focus();
        }
        ctx.request_repaint();
    }
}
