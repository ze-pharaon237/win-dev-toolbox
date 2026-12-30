//! La page « Clavier et souris » de l'aide : tout ce qu'on ne devine pas en regardant l'écran (RG-413).

use eframe::egui::{Grid, Label, RichText, Ui};

use super::syntaxes::{COLUMN_SPACING, ROW_HEIGHT};
use crate::tools::notepad::{domain::settings::NotepadSettings, texts::Texts};

pub fn show(ui: &mut Ui, texts: &Texts, settings: &NotepadSettings) {
    Grid::new("gestures")
        .num_columns(2)
        .striped(true)
        .min_row_height(ROW_HEIGHT)
        .spacing([COLUMN_SPACING, 2.0])
        .show(ui, |ui| {
            for (gesture, effect) in texts.gestures(settings) {
                ui.strong(gesture);
                ui.label(effect);
                ui.end_row();
            }
        });
    for text in &texts.gesture_notes {
        ui.add(Label::new(RichText::new(text).weak()).wrap());
    }
}
