//! La sélection d'un champ qu'egui perd en ouvrant le menu du clic droit (RG-149, RG-281).

use eframe::egui::{Id, PointerButton, Response, TextEdit, Ui, text::CCursorRange};

#[cfg(test)]
#[path = "kept_selection_test.rs"]
mod kept_selection_test;

#[derive(Default)]
pub struct KeptSelection {
    /// À garder tant que le bouton droit est enfoncé ou le menu ouvert.
    range: Option<CCursorRange>,
    is_menu_open: bool,
    /// Le clavier revient au champ à l'image qui suit un choix dans le menu.
    takes_focus: bool,
}

impl KeptSelection {
    pub fn is_menu_open(&self) -> bool {
        self.is_menu_open
    }

    /// Vrai si le clavier n'est pas encore revenu au champ.
    pub fn takes_focus(&self) -> bool {
        self.takes_focus
    }

    pub fn ask_focus(&mut self) {
        self.takes_focus = true;
    }

    pub fn forget(&mut self) {
        self.range = None;
    }

    /// Rend le clavier au champ. Pas pendant le clic lui-même : egui le retire au champ quand on clique
    /// ailleurs.
    pub fn give_focus(&mut self, ui: &Ui, id: Id) {
        if self.takes_focus && !ui.input(|input| input.pointer.any_click()) {
            self.takes_focus = false;
            ui.memory_mut(|memory| memory.request_focus(id));
        }
    }

    /// Avant le champ : egui efface la sélection quand le bouton droit s'enfonce, et de nouveau quand
    /// un clic dans le menu retire le clavier au champ.
    pub fn before_field(&mut self, ui: &Ui, id: Id) {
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
            self.range = selected(ui, id);
        } else if !down && !self.is_menu_open && !self.takes_focus {
            self.range = None;
        }
    }

    /// Après le champ. Un clic droit sur la sélection la garde. Ailleurs, il l'enlève, comme dans Windows.
    pub fn after_field(&mut self, ui: &Ui, id: Id) {
        let Some(kept) = self.range else {
            return;
        };
        let Some(mut state) = TextEdit::load_state(ui.ctx(), id) else {
            return;
        };
        let range = state.cursor.char_range();
        if range.is_some_and(|now| kept.contains(now)) {
            state.cursor.set_char_range(Some(kept));
            TextEdit::store_state(ui.ctx(), id, state);
        } else {
            self.range = None;
        }
    }

    /// Après le menu, ouvert avec `response.context_menu`.
    pub fn after_menu(&mut self, response: &Response) {
        self.is_menu_open = response.context_menu_opened();
    }

    pub fn select_all(&mut self, ui: &Ui, id: Id, text: &str) {
        let mut state = TextEdit::load_state(ui.ctx(), id).unwrap_or_default();
        let everything = CCursorRange::select_all_str(text);
        state.cursor.set_char_range(Some(everything));
        TextEdit::store_state(ui.ctx(), id, state);
        self.range = Some(everything);
        self.takes_focus = true;
    }
}

/// La sélection d'un champ, si elle contient quelque chose.
pub fn selected(ui: &Ui, id: Id) -> Option<CCursorRange> {
    let range = TextEdit::load_state(ui.ctx(), id)?.cursor.char_range()?;
    (!range.is_empty()).then_some(range)
}
