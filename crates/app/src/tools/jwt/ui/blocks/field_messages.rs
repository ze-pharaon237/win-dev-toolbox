//! Les messages d'un champ : JSON incorrect, texte trop long.

use eframe::egui::Ui;

use crate::{
    tools::jwt::{
        domain::analysis::{Field, JsonError},
        texts::Texts,
    },
    ui::components::{
        messages::{field_messages::bottom_messages, message},
        text_field::TextField,
    },
};

/// RG-125 : RAM prise par un JSON modifiable, mesurée au cadrage.
pub const JSON_MEMORY_PER_BYTE: usize = 260;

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
        message::error(
            ui,
            &texts
                .common()
                .too_long
                .replace("{limit}", &texts.size(limit)),
        );
    }
}
