//! Le menu du clic droit d'un champ (RG-149), et la sélection qu'egui perd en l'ouvrant.

use eframe::egui::{
    Button, Event, Id, PointerButton, TextEdit, Ui, ViewportCommand, text::CCursorRange,
};

use super::{Access, Options, TextField};

impl TextField {
    /// Avant le champ : egui efface la sélection quand le bouton droit s'enfonce, et de nouveau quand
    /// un clic dans le menu retire le clavier au champ.
    pub(super) fn prepare_menu(&mut self, ui: &Ui, id: Id) {
        if self.cuts && !self.takes_focus {
            self.cuts = false;
            // Le champ coupe lui-même : `Ctrl` + `Z` l'annule.
            ui.input_mut(|input| input.events.push(Event::Cut));
        }
        let (pressed, down) = ui.input(|input| {
            let pointer = &input.pointer;
            (
                pointer.button_pressed(PointerButton::Secondary),
                // Le menu s'ouvre au relâchement, après cette lecture.
                pointer.button_down(PointerButton::Secondary)
                    || pointer.button_released(PointerButton::Secondary),
            )
        });
        if pressed {
            self.kept_selection = selected(ui, id);
        } else if !down && !self.is_menu_open && !self.takes_focus {
            self.kept_selection = None;
        }
    }

    /// Un clic droit sur la sélection la garde. Ailleurs, il déplace le curseur, comme dans Windows.
    pub(super) fn keep_selection(&mut self, ui: &Ui, id: Id) {
        let Some(kept) = self.kept_selection else {
            return;
        };
        let Some(mut state) = TextEdit::load_state(ui.ctx(), id) else {
            return;
        };
        if state
            .cursor
            .char_range()
            .is_some_and(|now| kept.contains(now))
        {
            state.cursor.set_char_range(Some(kept));
            TextEdit::store_state(ui.ctx(), id, state);
        } else {
            self.kept_selection = None;
        }
    }

    /// RG-149
    pub(super) fn editor_menu(&mut self, ui: &mut Ui, options: &Options<'_>) {
        let texts = options.texts;
        let selection = selected(ui, options.id);
        let has_selection = selection.is_some();
        // Masqué, egui effacerait le texte sans le copier.
        if menu_item(ui, &texts.cut, has_selection && !options.is_masked) {
            self.cuts = true;
            self.takes_focus = true;
        }
        if menu_item(ui, &texts.copy, has_selection)
            && let Some(selection) = selection
        {
            ui.copy_text(selection.slice_str(&self.text).to_owned());
            self.takes_focus = true;
        }
        if menu_item(ui, &texts.paste, true) {
            self.ask_paste(ui);
        }
        if menu_item(ui, &texts.select_all, !self.text.is_empty()) {
            self.select_all(ui, options.id);
        }
    }

    /// RG-14 : la fenêtre lit le presse-papiers maintenant, et le texte arrive dans le champ comme
    /// avec `Ctrl` + `V`.
    fn ask_paste(&mut self, ui: &Ui) {
        self.takes_focus = true;
        ui.ctx().send_viewport_cmd(ViewportCommand::RequestPaste);
    }

    /// RG-152 : comme « Tout sélectionner », puis `Ctrl` + `V`.
    pub fn ask_replacement(&mut self, ui: &Ui, id: Id) {
        self.select_all(ui, id);
        self.ask_paste(ui);
    }

    fn select_all(&mut self, ui: &Ui, id: Id) {
        let mut state = TextEdit::load_state(ui.ctx(), id).unwrap_or_default();
        let everything = CCursorRange::select_all_str(&self.text);
        state.cursor.set_char_range(Some(everything));
        TextEdit::store_state(ui.ctx(), id, state);
        self.kept_selection = Some(everything);
        self.takes_focus = true;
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

/// La sélection d'un champ modifiable, si elle contient quelque chose.
fn selected(ui: &Ui, id: Id) -> Option<CCursorRange> {
    let range = TextEdit::load_state(ui.ctx(), id)?.cursor.char_range()?;
    (!range.is_empty()).then_some(range)
}

/// Rend vrai si la ligne est choisie. Le menu se ferme alors.
fn menu_item(ui: &mut Ui, text: &str, is_enabled: bool) -> bool {
    let is_chosen = ui.add_enabled(is_enabled, Button::new(text)).clicked();
    if is_chosen {
        ui.close();
    }
    is_chosen
}
