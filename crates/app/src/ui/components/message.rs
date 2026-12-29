//! Les messages affichés dans un outil (F-04) : ce qui s'est passé et quoi faire (RG-16).
//! RG-15 : un message ne cite jamais le texte saisi.

use eframe::egui::{Label, RichText, Ui};
use egui_phosphor::regular as icons;

use crate::ui::theme;

/// Toujours une icône et un texte, jamais seulement une couleur.
pub fn error(ui: &mut Ui, text: &str) {
    let color = ui.visuals().error_fg_color;
    row(
        ui,
        RichText::new(icons::X_CIRCLE).color(color),
        RichText::new(text).color(color),
    );
}

pub fn warning(ui: &mut Ui, text: &str) {
    let color = ui.visuals().warn_fg_color;
    row(
        ui,
        RichText::new(icons::WARNING).color(color),
        RichText::new(text).color(color),
    );
}

pub fn success(ui: &mut Ui, text: &str) {
    let color = theme::success(ui.visuals());
    row(
        ui,
        RichText::new(icons::CHECK_CIRCLE).color(color),
        RichText::new(text).color(color),
    );
}

pub fn info(ui: &mut Ui, text: &str) {
    row(
        ui,
        RichText::new(icons::INFO).weak(),
        RichText::new(text).weak(),
    );
}

fn row(ui: &mut Ui, icon: RichText, text: RichText) {
    ui.horizontal_top(|ui| {
        ui.label(icon);
        // Un long message passe à la ligne.
        ui.add(Label::new(text).wrap());
    });
}
