//! Les boutons communs aux blocs : copier, coller et le cadenas (RG-139, RG-150, RG-152, RG-153).

use eframe::egui::Ui;
use egui_phosphor::regular as icons;

use super::icon_button::{self, Look};
use crate::{core::i18n::FieldTexts, ui::components::text_field::TextField};

/// « Copier » et « Coller » d'un bloc, cliqués ou non pendant cette image.
#[derive(Default)]
pub struct Clicks {
    copy: bool,
    paste: bool,
}

impl Clicks {
    pub fn copy_and_paste(&mut self, ui: &mut Ui, texts: &FieldTexts, block: &str, can_copy: bool) {
        self.show(ui, texts, block, can_copy, true);
    }

    pub fn show(
        &mut self,
        ui: &mut Ui,
        texts: &FieldTexts,
        block: &str,
        can_copy: bool,
        can_paste: bool,
    ) {
        let icon = icons::CLIPBOARD_TEXT;
        self.paste = icon_button::show(ui, icon, &texts.replace, Some(block), can_paste);
        self.copy = copy_button(ui, texts, block, can_copy);
    }

    /// Colle dans le champ si c'est demandé. Rend vrai s'il faut copier le bloc.
    pub fn apply(&self, ui: &Ui, field: &mut TextField) -> bool {
        if self.paste {
            field.ask_replacement(ui);
        }
        self.copy
    }
}

pub fn copy_button(ui: &mut Ui, texts: &FieldTexts, block: &str, can_copy: bool) -> bool {
    icon_button::show(ui, icons::COPY, &texts.copy, Some(block), can_copy)
}

/// RG-150, RG-714
pub fn lock_button(
    ui: &mut Ui,
    texts: &FieldTexts,
    block: &str,
    is_locked: bool,
    is_enabled: bool,
) -> bool {
    let (icon, text, look) = if is_locked {
        (icons::LOCK_SIMPLE, &texts.locked, Look::Locked)
    } else {
        (icons::LOCK_SIMPLE_OPEN, &texts.unlocked, Look::Plain)
    };
    icon_button::styled(ui, icon, text, Some(block), is_enabled, look)
}
