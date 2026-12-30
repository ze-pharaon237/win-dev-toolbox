//! La barre du bas : l'enregistrement et la taille de la note (RG-356), et l'aide des raccourcis.

use eframe::egui::{Align, Label, Layout, RichText, Ui};
use egui_phosphor::regular as icons;

use crate::{
    tools::notepad::{domain::keeping::SaveState, texts::Texts},
    ui::theme,
};

pub const HEIGHT: f32 = 24.0;

/// `help` : pendant que les lettres des raccourcis sont affichées (RG-371).
pub fn show(ui: &mut Ui, texts: &Texts, state: SaveState, help: Option<String>, characters: usize) {
    // Sinon, la ligne prend la hauteur d'un bouton, dépasse de la page, et toute la page défile.
    ui.spacing_mut().interact_size.y = HEIGHT;
    ui.horizontal(|ui| {
        match state {
            SaveState::Untouched => {}
            SaveState::Saved => {
                let color = theme::success(ui.visuals());
                let text = format!("{} {}", icons::CHECK, texts.saved);
                ui.label(RichText::new(text).color(color));
            }
            SaveState::Saving => {
                ui.weak(&texts.saving);
            }
            SaveState::NotSaved(failure) => {
                let color = ui.visuals().error_fg_color;
                let text = format!("{} {}", icons::X_CIRCLE, texts.not_saved(failure));
                ui.label(RichText::new(text).color(color));
            }
        }
        if let Some(help) = help {
            ui.weak(help);
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let text = texts.characters(characters);
            ui.add(Label::new(RichText::new(text).weak()).selectable(false));
        });
    });
}
