//! Les raccourcis de la barre au clavier, et leurs lettres quand la touche est maintenue (F-79, RG-370 à
//! RG-372, RG-397).

use std::time::Duration;

use eframe::egui::{Align2, Event, FontId, Id, Key, LayerId, Order, Rect, Response, Ui, vec2};

use crate::tools::notepad::{
    domain::shortcuts::{HeldKey, Shortcut},
    texts::Texts,
};

/// RG-371 : un tiers de seconde.
const DELAY: f64 = 1.0 / 3.0;
const LETTER_SIZE: f32 = 11.0;
const PADDING: f32 = 3.0;

#[derive(Default)]
pub struct ShortcutKeys {
    held_since: Option<f64>,
    /// RG-372 : une autre touche a été pressée en même temps, comme `Alt` + `Tab`.
    is_other_use: bool,
    is_shown: bool,
    /// RG-456 : `Ctrl` + `S`, quelle que soit la touche choisie.
    is_save_asked: bool,
}

impl ShortcutKeys {
    /// Rend les raccourcis demandés, et les retire de ce que la note va recevoir.
    pub fn take(&mut self, ui: &Ui, held: HeldKey) -> Vec<Shortcut> {
        let mut asked = Vec::new();
        let mut is_other_use = false;
        // `Alt` + une lettre arrive aussi comme une lettre tapée, juste après.
        let mut is_letter_ignored = false;
        let mut is_save_asked = false;
        ui.input_mut(|input| {
            input.events.retain(|event| match event {
                // Windows annonce aussi `Alt`, `Ctrl` et `Maj` elles-mêmes, et les répète.
                Event::Key { key, .. } if is_modifier(*key) => true,
                Event::Key {
                    key: pressed,
                    pressed: true,
                    modifiers,
                    repeat,
                    ..
                } => {
                    is_letter_ignored = HeldKey::Alt.is_held(modifiers.alt, modifiers.ctrl);
                    let is_ctrl = HeldKey::Ctrl.is_held(modifiers.alt, modifiers.ctrl);
                    if *pressed == Key::S && is_ctrl && !modifiers.shift {
                        is_save_asked = true;
                        is_other_use = true;
                        return false;
                    }
                    let is_held = held.is_held(modifiers.alt, modifiers.ctrl);
                    let shortcut = letter(*pressed)
                        .and_then(|letter| Shortcut::find(letter, modifiers.shift, held))
                        .filter(|_| is_held);
                    let Some(shortcut) = shortcut else {
                        is_other_use = true;
                        return true;
                    };
                    if !repeat {
                        asked.push(shortcut);
                    }
                    false
                }
                Event::Text(_) => !std::mem::take(&mut is_letter_ignored),
                Event::Copy | Event::Cut | Event::Paste(_) => {
                    is_other_use = true;
                    true
                }
                _ => true,
            });
        });
        self.is_save_asked = is_save_asked;
        self.follow(ui, held, is_other_use);
        asked
    }

    /// Dans l'image de `take`.
    pub fn is_save_asked(&self) -> bool {
        self.is_save_asked
    }

    fn follow(&mut self, ui: &Ui, key: HeldKey, is_other_use: bool) {
        let (modifiers, now, is_focused) =
            ui.input(|input| (input.modifiers, input.time, input.focused));
        self.is_shown = false;
        if !is_focused || !key.is_held(modifiers.alt, modifiers.ctrl) {
            self.held_since = None;
            self.is_other_use = false;
            return;
        }
        self.is_other_use |= is_other_use;
        let elapsed = now - *self.held_since.get_or_insert(now);
        if elapsed >= DELAY {
            self.is_shown = !self.is_other_use;
        } else {
            let left = Duration::from_secs_f64(DELAY - elapsed);
            ui.ctx().request_repaint_after(left);
        }
    }

    pub fn is_shown(&self) -> bool {
        self.is_shown
    }

    /// RG-370, RG-371 : l'info-bulle avec le raccourci, et sa lettre. Rend vrai si on a cliqué.
    pub fn finish(
        &self,
        ui: &Ui,
        response: Response,
        texts: &Texts,
        name: &str,
        (key, shortcut): (HeldKey, Shortcut),
    ) -> bool {
        self.paint(ui, response.rect, (key, shortcut));
        let help = texts.with_shortcut(name, key, shortcut);
        response.on_hover_text(help).clicked()
    }

    /// La lettre d'un bouton, à cheval sur son bord du bas.
    fn paint(&self, ui: &Ui, button: Rect, (key, shortcut): (HeldKey, Shortcut)) {
        if !self.is_shown {
            return;
        }
        let layer = LayerId::new(Order::Foreground, Id::unique("shortcut_letters"));
        let painter = ui.ctx().layer_painter(layer);
        let visuals = ui.visuals();
        let shift = if shortcut.has_shift(key) {
            egui_phosphor::regular::ARROW_FAT_UP
        } else {
            ""
        };
        let text = format!("{shift}{}", shortcut.letter());
        let font = FontId::proportional(LETTER_SIZE);
        // Les couleurs du thème à l'envers, pour se détacher du bouton.
        let galley = painter.layout_no_wrap(text, font, visuals.panel_fill);
        let size = galley.size() + vec2(4.0, 1.0) * PADDING;
        let place = Align2::CENTER_CENTER.anchor_size(button.center_bottom(), size);
        painter.rect_filled(place, PADDING, visuals.text_color());
        let text = Align2::CENTER_CENTER.anchor_size(place.center(), galley.size());
        painter.galley(text.min, galley, visuals.panel_fill);
    }
}

fn is_modifier(key: Key) -> bool {
    matches!(
        key,
        Key::AltLeft
            | Key::AltRight
            | Key::ControlLeft
            | Key::ControlRight
            | Key::ShiftLeft
            | Key::ShiftRight
    )
}

fn letter(key: Key) -> Option<char> {
    let mut letters = key.name().chars();
    let letter = letters.next()?;
    (letter.is_ascii_uppercase() && letters.next().is_none()).then_some(letter)
}
