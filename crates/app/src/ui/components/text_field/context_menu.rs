//! Le menu du clic droit d'un champ (RG-149).

use eframe::egui::{Button, Event, Id, Ui, ViewportCommand};

use super::{Access, Options, TextField};
use crate::ui::components::selection::kept_selection;

impl TextField {
    /// « Couper » choisi dans le menu, une fois le clavier revenu au champ.
    pub(super) fn cut_if_asked(&mut self, ui: &Ui) {
        if self.cuts && !self.kept.takes_focus() {
            self.cuts = false;
            // Le champ coupe lui-même : `Ctrl` + `Z` l'annule.
            ui.input_mut(|input| input.events.push(Event::Cut));
        }
    }

    /// RG-149
    pub(super) fn editor_menu(&mut self, ui: &mut Ui, options: &Options<'_>) {
        let texts = options.texts;
        let selection = kept_selection::selected(ui, options.id);
        let has_selection = selection.is_some();
        // Masqué, egui effacerait le texte sans le copier.
        if menu_item(ui, &texts.cut, has_selection && !options.is_masked) {
            self.cuts = true;
            self.kept.ask_focus();
        }
        if menu_item(ui, &texts.copy, has_selection)
            && let Some(selection) = selection
        {
            ui.copy_text(selection.slice_str(&self.text).to_owned());
            self.kept.ask_focus();
        }
        if menu_item(ui, &texts.paste, true) {
            self.ask_paste(ui);
        }
        if menu_item(ui, &texts.select_all, !self.text.is_empty()) {
            self.kept.select_all(ui, options.id, &self.text);
        }
    }

    /// RG-14 : la fenêtre lit le presse-papiers maintenant, et le texte arrive dans le champ comme
    /// avec `Ctrl` + `V`.
    fn ask_paste(&mut self, ui: &Ui) {
        self.kept.ask_focus();
        ui.ctx().send_viewport_cmd(ViewportCommand::RequestPaste);
    }

    /// RG-152 : comme « Tout sélectionner », puis `Ctrl` + `V`.
    pub fn ask_replacement(&mut self, ui: &Ui, id: Id) {
        self.kept.select_all(ui, id, &self.text);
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
