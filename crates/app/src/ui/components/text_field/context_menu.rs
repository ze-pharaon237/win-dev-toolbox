//! Le menu du clic droit d'un champ (RG-149).

use eframe::egui::{Button, Ui, ViewportCommand};

use super::{Access, Options, TextField};

impl TextField {
    /// RG-149
    pub(super) fn editor_menu(&mut self, ui: &mut Ui, options: &Options<'_>) {
        let texts = options.texts;
        let has_selection = !self.selection.is_empty();
        // Masqué, le texte serait effacé sans être copié.
        if menu_item(ui, &texts.cut, has_selection && !options.is_masked) {
            // Fait une fois le clavier revenu au champ.
            self.cuts = true;
            self.takes_focus = true;
        }
        if menu_item(ui, &texts.copy, has_selection) {
            ui.copy_text(self.text[self.selection.range()].to_owned());
            self.takes_focus = true;
        }
        if menu_item(ui, &texts.paste, true) {
            self.ask_paste(ui);
        }
        if menu_item(ui, &texts.select_all, !self.text.is_empty()) {
            self.select_all();
            self.takes_focus = true;
        }
    }

    /// RG-14 : la fenêtre lit le presse-papiers maintenant, et le texte arrive dans le champ comme
    /// avec `Ctrl` + `V`.
    fn ask_paste(&mut self, ui: &Ui) {
        self.takes_focus = true;
        ui.ctx().send_viewport_cmd(ViewportCommand::RequestPaste);
    }

    /// RG-152 : comme « Tout sélectionner », puis `Ctrl` + `V`.
    pub fn ask_replacement(&mut self, ui: &Ui) {
        self.select_all();
        self.ask_paste(ui);
    }

    /// RG-149 : sans sélection possible, tout le texte est copié ou remplacé.
    pub(super) fn read_only_menu(&mut self, ui: &mut Ui, options: &Options<'_>) {
        if menu_item(ui, &options.texts.copy, !self.text.is_empty()) {
            ui.copy_text(self.text.clone());
        }
        let can_paste = options.access != Access::ReadOnly;
        if menu_item(ui, &options.texts.paste, can_paste) {
            self.ask_paste(ui);
        }
    }
}

/// Rend vrai si la ligne est choisie. Le menu se ferme alors.
fn menu_item(ui: &mut Ui, text: &str, is_enabled: bool) -> bool {
    let is_chosen = ui.add_enabled(is_enabled, Button::new(text)).clicked();
    if is_chosen {
        ui.close();
    }
    is_chosen
}
