//! Un bouton avec un texte : celui qui supprime, et la place qu'il prend dans une barre.

use eframe::egui::{Button, RichText, TextStyle, Ui};

/// RG-713 : ce qui supprime ou efface est écrit en rouge.
pub fn removal(ui: &Ui, text: impl Into<String>) -> Button<'static> {
    Button::new(RichText::new(text).color(ui.visuals().error_fg_color))
}

/// Avec l'espace qui le sépare du suivant.
pub fn width(ui: &Ui, text: &str) -> f32 {
    let font = TextStyle::Button.resolve(ui.style());
    let color = ui.visuals().text_color();
    let text = ui.painter().layout_no_wrap(text.to_owned(), font, color);
    let spacing = ui.spacing();
    text.size().x + 2.0 * spacing.button_padding.x + spacing.item_spacing.x
}
