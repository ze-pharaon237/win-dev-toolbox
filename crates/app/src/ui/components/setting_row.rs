//! Une ligne de la page Réglages, et le titre d'un groupe de lignes (F-10).

use eframe::egui::{Align, Button, Frame, Layout, Margin, RichText, Ui};

use crate::ui::style;

const ROW_PADDING: Margin = Margin::symmetric(16, 12);

/// Le titre d'un groupe de réglages.
pub fn section(ui: &mut Ui, title: &str) {
    ui.add_space(style::SECTION_SPACING);
    ui.label(RichText::new(title).size(style::SECTION_TITLE_SIZE));
}

/// Une ligne : le nom et l'aide à gauche, `content` à droite.
pub fn row(ui: &mut Ui, name: &str, help: &str, content: impl FnOnce(&mut Ui)) {
    Frame::new()
        .fill(ui.visuals().window_fill)
        .stroke(ui.visuals().window_stroke)
        .corner_radius(style::CARD_RADIUS)
        .inner_margin(ROW_PADDING)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(name);
                    ui.weak(help);
                });
                ui.with_layout(Layout::right_to_left(Align::Center), content);
            });
        });
}

/// Une ligne avec plusieurs choix. Rend celui qui est cliqué.
pub fn choices<'a, T: Copy + PartialEq>(
    ui: &mut Ui,
    name: &str,
    help: &str,
    current: T,
    choices: impl IntoIterator<Item = (T, &'a str), IntoIter: DoubleEndedIterator>,
) -> Option<T> {
    let mut clicked = None;
    row(ui, name, help, |ui| {
        // De droite à gauche : la liste est donc parcourue à l'envers.
        for (value, label) in choices.into_iter().rev() {
            let button = Button::selectable(value == current, label);
            if ui.add(button.frame_when_inactive(true)).clicked() {
                clicked = Some(value);
            }
        }
    });
    clicked
}
