//! Un texte mis en page par l'appelant, à sélectionner à la souris d'une ligne à l'autre, et dont les
//! lignes se cliquent (RG-281, RG-312). C'est un seul champ, non modifiable : avec un texte par ligne,
//! egui perdrait la sélection dès qu'une de ses extrémités sort de l'écran.

use std::sync::Arc;

use eframe::egui::{
    Button, CursorIcon, Frame, Galley, Id, Key, PointerButton, Pos2, Rect, Shape, TextBuffer,
    TextEdit, Ui, Vec2,
    text::{CCursor, CCursorRange},
};

use super::selection_scroll::{self, Axes};
use crate::core::i18n::FieldTexts;

/// Ce que désigne la souris ou le curseur, en nombre de caractères depuis le début du texte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    /// Le début de la ligne à l'écran.
    pub row: usize,
    /// Le caractère lui-même. Vide à côté du texte, ou si le curseur est au début de la ligne.
    pub letter: Option<usize>,
}

pub struct Shown {
    /// Où commence le texte à l'écran.
    pub origin: Pos2,
    pub hovered: Option<Place>,
    /// Un clic simple, ou `Entrée`. Jamais la fin d'une sélection.
    pub activated: Option<Place>,
}

#[derive(Default)]
pub struct SelectableText {
    /// La sélection à garder tant que le bouton droit est enfoncé ou le menu ouvert, comme `TextField`.
    kept_selection: Option<CCursorRange>,
    is_menu_open: bool,
    takes_focus: bool,
    /// Le curseur n'est montré que si je me sers du clavier.
    uses_keyboard: bool,
}

impl SelectableText {
    /// À appeler dans une zone défilante. `galley` est la mise en page de `text`.
    pub fn show(
        &mut self,
        ui: &mut Ui,
        id: Id,
        text: &str,
        galley: &Arc<Galley>,
        texts: &FieldTexts,
    ) -> Shown {
        // Pas pendant le clic lui-même : egui retire le clavier au champ quand on clique ailleurs.
        if self.takes_focus && !ui.input(|input| input.pointer.any_click()) {
            self.takes_focus = false;
            ui.memory_mut(|memory| memory.request_focus(id));
        }
        let had_menu = self.is_menu_open;
        self.keep_before(ui, id);
        let visible = ui.clip_rect();
        let under = ui.painter().add(Shape::Noop);
        ui.spacing_mut().interact_size.y = 0.0;
        let output = TextEdit::multiline(&mut &*text)
            .id(id)
            .frame(Frame::NONE)
            .desired_rows(1)
            .desired_width(f32::INFINITY)
            // Sinon, arriver au clavier ferait défiler tout en bas.
            .cursor_at_end(false)
            // `Entrée` sert à ouvrir une ligne.
            .return_key(None)
            .layouter(&mut |_: &Ui, _: &dyn TextBuffer, _| Arc::clone(galley))
            .show(ui);
        let response = output.response.response;
        let origin = output.galley_pos;
        selection_scroll::follow_selection(ui, &response, visible, Axes::Vertical);
        self.keep_after(ui, id);

        let pointed = |pointer: Option<Pos2>| place_at(galley, pointer? - origin);
        let hovered = pointed(response.hover_pos());
        // Un double clic sélectionne un mot : son deuxième clic annule l'effet du premier.
        let is_clicked = response.clicked() && !response.triple_clicked() && !had_menu;
        let clicked = pointed(response.interact_pointer_pos()).filter(|_| is_clicked);

        let cursor = TextEdit::load_state(ui.ctx(), id).and_then(|state| state.cursor.char_range());
        let cursor = cursor.unwrap_or_default();
        let has_focus = response.has_focus();
        self.follow_keyboard(ui, has_focus);
        let mut entered = None;
        if has_focus && self.uses_keyboard {
            let area = galley.pos_from_cursor(cursor.primary);
            let line = area.translate(origin.to_vec2());
            let row = Rect::from_x_y_ranges(response.rect.x_range(), line.y_range());
            let color = ui.visuals().faint_bg_color;
            ui.painter().set(under, Shape::rect_filled(row, 2.0, color));
            let stroke = ui.visuals().text_cursor.stroke;
            ui.painter().vline(line.left(), line.y_range(), stroke);
            if cursor.is_empty() && ui.input(|input| input.key_pressed(Key::Enter)) {
                entered = Some(place_of(galley, cursor.primary));
            }
        }

        response.context_menu(|ui| self.menu(ui, id, text, texts));
        self.is_menu_open = response.context_menu_opened();
        Shown {
            origin,
            hovered: hovered.filter(|_| !response.dragged()),
            activated: clicked.or(entered),
        }
    }

    /// Le texte a changé : l'ancienne sélection désignerait autre chose.
    pub fn forget_selection(&mut self, ui: &Ui, id: Id) {
        self.kept_selection = None;
        if let Some(mut state) = TextEdit::load_state(ui.ctx(), id) {
            let cursor = state.cursor.char_range().map(|range| range.primary);
            state.cursor.set_char_range(cursor.map(CCursorRange::one));
            TextEdit::store_state(ui.ctx(), id, state);
        }
    }

    fn follow_keyboard(&mut self, ui: &Ui, has_focus: bool) {
        let (is_pressed, has_moved) = ui.input(|input| {
            let keys = [
                Key::ArrowUp,
                Key::ArrowDown,
                Key::ArrowLeft,
                Key::ArrowRight,
                Key::Home,
                Key::End,
                Key::Tab,
                Key::Enter,
            ];
            let mut keys = keys.into_iter();
            (
                input.pointer.any_pressed(),
                keys.any(|key| input.key_pressed(key)),
            )
        });
        self.uses_keyboard = has_focus && !is_pressed && (self.uses_keyboard || has_moved);
    }

    /// Avant le champ : egui efface la sélection quand le bouton droit s'enfonce.
    fn keep_before(&mut self, ui: &Ui, id: Id) {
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

    /// Un clic droit sur la sélection la garde. Ailleurs, il l'enlève, comme dans Windows.
    fn keep_after(&mut self, ui: &Ui, id: Id) {
        let Some(kept) = self.kept_selection else {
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
            self.kept_selection = None;
        }
    }

    fn menu(&mut self, ui: &mut Ui, id: Id, text: &str, texts: &FieldTexts) {
        let selection = selected(ui, id);
        let copy = Button::new(&texts.copy);
        if ui.add_enabled(selection.is_some(), copy).clicked()
            && let Some(selection) = selection
        {
            ui.copy_text(selection.slice_str(text).to_owned());
            self.takes_focus = true;
            ui.close();
        }
        if ui.button(&texts.select_all).clicked() {
            let mut state = TextEdit::load_state(ui.ctx(), id).unwrap_or_default();
            let everything = CCursorRange::select_all_str(text);
            state.cursor.set_char_range(Some(everything));
            TextEdit::store_state(ui.ctx(), id, state);
            self.kept_selection = Some(everything);
            self.takes_focus = true;
            ui.close();
        }
    }
}

/// Montre qu'un clic fera quelque chose, à la place du curseur de texte.
pub fn show_as_link(ui: &Ui) {
    ui.set_cursor_icon(CursorIcon::PointingHand);
}

/// La sélection, si elle contient quelque chose.
fn selected(ui: &Ui, id: Id) -> Option<CCursorRange> {
    let range = TextEdit::load_state(ui.ctx(), id)?.cursor.char_range()?;
    (!range.is_empty()).then_some(range)
}

/// `position` : depuis le début du texte. Rien entre deux lignes éloignées.
fn place_at(galley: &Galley, position: Vec2) -> Option<Place> {
    let mut start = 0;
    for row in &galley.rows {
        if row.rect().y_range().contains(position.y) {
            let x = position.x - row.pos.x;
            let mut glyphs = row.glyphs.iter();
            let letter = glyphs.position(|glyph| glyph.logical_rect().x_range().contains(x));
            return Some(Place {
                row: start,
                letter: letter.map(|letter| start + letter),
            });
        }
        start += row.char_count_including_newline().0;
    }
    None
}

fn place_of(galley: &Galley, cursor: CCursor) -> Place {
    let index = cursor.index.0;
    let mut start = 0;
    for row in &galley.rows {
        let next = start + row.char_count_including_newline().0;
        if index < next {
            break;
        }
        // La toute fin du texte est sur la dernière ligne.
        if next > start {
            start = next;
        }
    }
    let row = start.min(index);
    Place {
        row,
        letter: (index > row).then_some(index),
    }
}
