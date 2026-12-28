//! Les messages autour d'un champ : JSON incorrect, texte trop long ou très gros.

use eframe::egui::{Frame, Margin, Panel, ScrollArea, Ui};

use super::text_field::{TextField, line_height};
use crate::{
    tools::jwt::{
        domain::analysis::{Field, JsonError},
        texts::{MEGABYTE, Texts},
    },
    ui::components::message,
};

/// RG-125 : RAM prise par un JSON modifiable, mesurée au cadrage.
pub const JSON_MEMORY_PER_BYTE: usize = 260;

/// Entre le champ et les messages du bas.
const MESSAGES_GAP: i8 = 6;

/// RG-138 : ce que les messages peuvent prendre, avec cet écart au champ. Ils lui laissent toujours
/// une ligne, et défilent si la place manque.
fn room_for_messages(ui: &Ui, gap: f32) -> f32 {
    (ui.available_height() - line_height(ui) - gap).max(0.0)
}

/// RG-71, RG-93 : ce qui ne va pas dans un JSON, sans jamais le citer (RG-15).
pub fn json_messages(ui: &mut Ui, field: &TextField, report: &Field, limit: usize, texts: &Texts) {
    let has_messages = field.too_long || report.error.is_some() || report.duplicate.is_some();
    bottom_messages(ui, has_messages, |ui| {
        too_long_message(ui, field, limit, texts);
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
pub fn too_long_message(ui: &mut Ui, field: &TextField, limit: usize, texts: &Texts) {
    if field.too_long {
        message::error(ui, &texts.too_long.replace("{limit}", &texts.size(limit)));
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
    // RG-138 : les messages du bas sont déjà placés.
    let room = room_for_messages(ui, ui.spacing().item_spacing.y);
    ScrollArea::vertical()
        .id_salt("large_warning")
        .auto_shrink([false, true])
        .min_scrolled_height(0.0)
        .max_height(room)
        .show(ui, |ui| {
            message::warning(ui, &text.replace("{memory}", &texts.size(memory)));
        });
}

/// Sous le champ, qui prend la place restante au-dessus. Rend la hauteur des messages en
/// entier, même s'ils défilent.
pub fn bottom_messages(ui: &mut Ui, has_messages: bool, add: impl FnOnce(&mut Ui)) -> f32 {
    if !has_messages {
        return 0.0;
    }
    let room = room_for_messages(ui, MESSAGES_GAP.into());
    let panel = Panel::bottom("messages")
        .frame(Frame::NONE.inner_margin(Margin {
            top: MESSAGES_GAP,
            ..Margin::ZERO
        }))
        .show_separator_line(false)
        .show(ui, |ui| {
            let messages = ScrollArea::vertical()
                .id_salt("messages")
                .auto_shrink([false, true])
                // Sans cela, le panneau garderait la hauteur de l'image précédente.
                .min_scrolled_height(room)
                .max_height(room)
                .show(ui, add);
            messages.content_size.y + f32::from(MESSAGES_GAP)
        });
    panel.inner
}
