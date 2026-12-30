//! Le menu du clic droit de la note (RG-149, RG-393, RG-432).

use eframe::egui::{Button, Ui};

use super::{NoteEditor, NoteRequest, keyboard};
use crate::tools::notepad::{
    domain::{copied_text::CopiedText, editing::Editing},
    texts::Texts,
};

impl NoteEditor {
    pub(super) fn show_menu(
        &mut self,
        ui: &mut Ui,
        editing: &mut Editing,
        copied: &mut CopiedText,
        texts: &Texts,
    ) {
        let common = texts.fields();
        // RG-432 : comme dans un navigateur.
        if let Some(link) = self.menu_link.clone() {
            if self.item(ui, &texts.copy_address, true) {
                ui.copy_text(link.address.to_string());
                self.request = Some(NoteRequest::LinkCopied);
            }
            let has_own_text = link.text != *link.address;
            if has_own_text && self.item(ui, &texts.copy_link_text, true) {
                ui.copy_text(link.text);
            }
            ui.separator();
        }
        let has_selection = !editing.selection().is_empty();
        if self.item(ui, &common.cut, has_selection) {
            keyboard::cut(ui, editing, copied);
            self.follow_text(editing);
            self.acted(ui);
        }
        if self.item(ui, &common.copy, has_selection) {
            keyboard::copy(ui, editing, copied);
        }
        if self.item(ui, &common.paste, true) {
            self.ask_paste(ui, false);
        }
        if self.item(ui, &texts.paste_plain, true) {
            self.ask_paste(ui, true);
        }
        if self.item(ui, &common.select_all, !editing.text().is_empty()) {
            editing.select_all();
        }
    }

    /// Rend vrai si la ligne est choisie. Le menu se ferme, et le clavier revient à la note.
    fn item(&mut self, ui: &mut Ui, text: &str, is_enabled: bool) -> bool {
        let is_chosen = ui.add_enabled(is_enabled, Button::new(text)).clicked();
        if is_chosen {
            ui.close();
            self.takes_focus = true;
        }
        is_chosen
    }
}
