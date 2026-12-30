//! La page « Clavier et souris » de l'aide : tout ce qu'on ne devine pas en regardant l'écran (RG-413).

use eframe::egui::{Grid, Label, RichText, TextStyle, TextWrapMode, Ui, WidgetText};

use super::syntaxes::{COLUMN_SPACING, ROW_HEIGHT};
use crate::tools::notepad::{domain::settings::NotepadSettings, texts::Texts};

const LONGEST_EFFECT: f32 = 330.0;

pub fn show(ui: &mut Ui, texts: &Texts, settings: &NotepadSettings) {
    Grid::new("gestures")
        .num_columns(2)
        .striped(true)
        .min_row_height(ROW_HEIGHT)
        .spacing([COLUMN_SPACING, 2.0])
        .show(ui, |ui| {
            for (gesture, effect) in texts.gestures(settings) {
                ui.strong(gesture);
                // Une longue phrase passe à la ligne : la bulle garde sa largeur. Sa hauteur est connue
                // avant de la placer, sinon la grille la mettrait trop bas.
                let width = ui.available_width().min(LONGEST_EFFECT);
                let effect = WidgetText::from(effect);
                let wrap = Some(TextWrapMode::Wrap);
                let effect = effect.into_galley(ui, wrap, width, TextStyle::Body);
                ui.add(Label::new(effect));
                ui.end_row();
            }
        });
    for text in &texts.gesture_notes {
        ui.add(Label::new(RichText::new(text).weak()).wrap());
    }
}
