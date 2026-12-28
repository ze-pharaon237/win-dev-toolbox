//! Les boutons communs aux blocs : copier, coller et le cadenas (RG-139, RG-150, RG-152, RG-153).

use eframe::egui::{Id, Ui};
use egui_phosphor::regular as icons;

use super::text_field::TextField;
use crate::{tools::jwt::texts::Texts, ui::components::icon_button};

/// « Copier » et « Coller » d'un bloc, cliqués ou non pendant cette image.
#[derive(Default)]
pub struct Clicks {
    copy: bool,
    paste: bool,
}

impl Clicks {
    pub fn copy_and_paste(&mut self, ui: &mut Ui, texts: &Texts, block: &str, can_copy: bool) {
        self.copy = icon_button::show(ui, icons::COPY, &texts.copy, Some(block), can_copy);
        self.paste =
            icon_button::show(ui, icons::CLIPBOARD_TEXT, &texts.replace, Some(block), true);
    }

    pub fn apply(&self, ui: &Ui, field: &mut TextField, id: Id) {
        if self.copy {
            // RG-153 : exactement ce qui est affiché.
            ui.copy_text(field.text().to_owned());
        }
        if self.paste {
            field.ask_replacement(ui, id);
        }
    }
}

/// RG-150
pub fn lock_button(
    ui: &mut Ui,
    texts: &Texts,
    block: &str,
    is_locked: bool,
    is_enabled: bool,
) -> bool {
    let (icon, text) = if is_locked {
        (icons::LOCK_SIMPLE, &texts.locked)
    } else {
        (icons::LOCK_SIMPLE_OPEN, &texts.unlocked)
    };
    icon_button::show(ui, icon, text, Some(block), is_enabled)
}
