//! Les messages autour d'un champ : JSON incorrect, texte trop long ou très gros.

use eframe::egui::{Frame, Margin, Panel, ScrollArea, Ui};

use super::text_field::TextField;
use crate::{
    tools::jwt::{
        PASTE_LIMIT,
        domain::analysis::{Field, JsonError},
        texts::{MEGABYTE, Texts},
    },
    ui::components::message,
};

/// RG-125 : RAM prise par un JSON modifiable, mesurée au cadrage.
pub const JSON_MEMORY_PER_BYTE: usize = 260;

/// RG-138 : ce que les messages laissent toujours au champ, au moins une ligne. Ils défilent si la
/// place manque.
const MIN_FIELD: f32 = 48.0;

/// RG-71, RG-93 : ce qui ne va pas dans un JSON, sans jamais le citer (RG-15).
pub fn json_messages(ui: &mut Ui, field: &TextField, report: &Field, texts: &Texts) {
    let has_messages = field.too_long || report.error.is_some() || report.duplicate.is_some();
    bottom_messages(ui, has_messages, |ui| {
        too_long_message(ui, field, texts);
        match report.error {
            Some(JsonError::At(position)) => {
                let text = texts
                    .json_error
                    .replace("{line}", &position.line.to_string());
                message::error(ui, &text.replace("{column}", &position.column.to_string()));
            }
            Some(JsonError::NotAnObject) => message::error(ui, &texts.not_an_object),
            None => {}
        }
        if let Some((first, second)) = report.duplicate {
            let text = texts.duplicate.replace("{first}", &first.to_string());
            message::warning(ui, &text.replace("{second}", &second.to_string()));
        }
    });
}

/// RG-100
pub fn too_long_message(ui: &mut Ui, field: &TextField, texts: &Texts) {
    if field.too_long {
        let limit = texts.size(PASTE_LIMIT);
        message::error(ui, &texts.too_long.replace("{limit}", &limit));
    }
}

/// RG-125 : au-dessus d'un gros texte, ce que coûte sa modification. Le choix est au cadenas.
pub fn large_warning(ui: &mut Ui, field: &TextField, memory_per_byte: usize, texts: &Texts) {
    if !field.is_large() {
        return;
    }
    let size = field.text().len();
    // Arrondi à 10 Mo : ce n'est qu'une estimation.
    let step = 10 * MEGABYTE;
    let memory = (size * memory_per_byte).div_ceil(step) * step;
    let text = texts.large.replace("{size}", &texts.size(size));
    message::warning(ui, &text.replace("{memory}", &texts.size(memory)));
}

/// Sous le champ, qui prend la place restante au-dessus.
pub fn bottom_messages(ui: &mut Ui, has_messages: bool, add: impl FnOnce(&mut Ui)) {
    if has_messages {
        let room = (ui.available_height() - MIN_FIELD).max(0.0);
        Panel::bottom("messages")
            .frame(Frame::NONE.inner_margin(Margin {
                top: 6,
                ..Margin::ZERO
            }))
            .show_separator_line(false)
            .show(ui, |ui| {
                ScrollArea::vertical()
                    .id_salt("messages")
                    .auto_shrink([false, true])
                    // Sans cela, le panneau garderait la hauteur de l'image précédente.
                    .min_scrolled_height(room)
                    .max_height(room)
                    .show(ui, add);
            });
    }
}
