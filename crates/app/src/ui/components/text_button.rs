//! La place d'un bouton avec un texte, pour choisir ce qui tient dans une barre.

use eframe::egui::{TextStyle, Ui};

/// Avec l'espace qui le sépare du suivant.
pub fn width(ui: &Ui, text: &str) -> f32 {
    let font = TextStyle::Button.resolve(ui.style());
    let color = ui.visuals().text_color();
    let text = ui.painter().layout_no_wrap(text.to_owned(), font, color);
    let spacing = ui.spacing();
    text.size().x + 2.0 * spacing.button_padding.x + spacing.item_spacing.x
}
