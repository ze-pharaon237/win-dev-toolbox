//! Les messages autour d'un champ de texte : sous lui, sans jamais le cacher (RG-138), et au-dessus
//! d'un très gros texte (RG-125).

use eframe::egui::{Frame, Margin, Panel, ScrollArea, Ui};

use super::message;
use crate::{
    core::i18n::FieldTexts,
    ui::components::text_field::{TextField, line_height},
};

/// Entre le champ et les messages du bas.
const MESSAGES_GAP: i8 = 6;

/// RG-138 : ce que les messages peuvent prendre, avec cet écart au champ. Ils lui laissent toujours
/// une ligne, et défilent si la place manque.
fn room_for_messages(ui: &Ui, gap: f32) -> f32 {
    (ui.available_height() - line_height(ui) - gap).max(0.0)
}

/// RG-125 : au-dessus d'un gros texte, pourquoi il s'ouvre en lecture seule. Le choix est au cadenas. Rend sa
/// hauteur en entier, même s'il défile. fix-0016 : `compact_size` est la taille sans la mise en forme, si
/// l'outil la connaît.
pub fn large_warning(
    ui: &mut Ui,
    field: &TextField,
    compact_size: Option<usize>,
    texts: &FieldTexts,
) -> f32 {
    if !field.is_large() {
        return 0.0;
    }
    let size = field.text().len();
    let size_name = texts.size(size);
    let compact = compact_size.map(|size| texts.size(size));
    // Deux tailles qui s'écrivent pareil n'apprennent rien.
    let text = match compact.filter(|compact| *compact != size_name) {
        Some(compact) => texts.large_formatted.replace("{compact}", &compact),
        None => texts.large.clone(),
    };
    let text = text.replace("{size}", &size_name);
    // RG-138 : les messages du bas sont déjà placés.
    let gap = ui.spacing().item_spacing.y;
    let room = room_for_messages(ui, gap);
    let warning = ScrollArea::vertical()
        .id_salt("large_warning")
        .auto_shrink([false, true])
        .min_scrolled_height(0.0)
        .max_height(room)
        .show(ui, |ui| {
            message::warning(ui, &text);
        });
    warning.content_size.y + gap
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
