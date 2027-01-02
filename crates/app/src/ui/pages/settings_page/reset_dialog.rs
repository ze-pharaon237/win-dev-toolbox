//! La confirmation avant de réinitialiser les réglages (RG-753).

use eframe::egui::Context;

use crate::{core::i18n::Language, ui::components::dialogs::dialog};

/// Rend la réponse, quand elle est donnée.
pub fn show(ctx: &Context, language: Language) -> Option<bool> {
    let (texts, common) = (&language.texts().settings, &language.texts().common);
    let buttons = [(true, &*texts.reset_action), (false, &*common.cancel)];
    dialog::show_removal(ctx, &texts.reset_title, buttons, false, |ui| {
        ui.label(&texts.reset_text);
        // RG-754
        ui.label(&texts.reset_kept);
    })
}
