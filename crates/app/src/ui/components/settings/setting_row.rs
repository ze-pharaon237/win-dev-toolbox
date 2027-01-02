//! Une ligne de la page Réglages (F-10).

use eframe::egui::{
    Align, Button, ComboBox, Layout, Margin, TextStyle, Ui, WidgetInfo, WidgetText,
    accesskit::Role, vec2,
};

use super::setting_block;
use crate::ui::components::dropdown;
use crate::ui::components::{card, first_letter};

const ROW_PADDING: Margin = Margin::symmetric(16, 12);
const LINE_GAP: f32 = 2.0;

/// Une ligne : le nom et l'aide à gauche, `content` à droite. Seule, elle a sa carte. Dans un bloc, un
/// trait la sépare de la précédente (RG-496).
pub fn row(ui: &mut Ui, name: &str, help: &str, content: impl FnOnce(&mut Ui)) {
    styled_row(ui, name.into(), help, content);
}

/// La même, avec un nom qui a sa mise en forme. Sans aide si elle est vide.
pub fn styled_row(ui: &mut Ui, name: WidgetText, help: &str, content: impl FnOnce(&mut Ui)) {
    if setting_block::is_inside(ui) {
        setting_block::separate(ui);
        line(ui, name, help, content);
        return;
    }
    let card = card::frame(ui).inner_margin(ROW_PADDING);
    card.show(ui, |ui| line(ui, name, help, content));
}

fn line(ui: &mut Ui, name: WidgetText, help: &str, content: impl FnOnce(&mut Ui)) {
    let lines = 2.0 * ui.text_style_height(&TextStyle::Body) + LINE_GAP;
    let size = vec2(ui.available_width(), lines);
    // De droite à gauche : l'aide passe à la ligne dans ce que `content` lui laisse.
    ui.allocate_ui_with_layout(size, Layout::right_to_left(Align::Center), |ui| {
        content(ui);
        ui.with_layout(Layout::top_down(Align::Min), |ui| {
            ui.spacing_mut().item_spacing.y = LINE_GAP;
            ui.label(name);
            if !help.is_empty() {
                ui.weak(help);
            }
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

/// ADR 0014 : au-delà de cinq choix, une liste déroulante. `current` : la valeur et son texte, même
/// si elle n'est pas dans la liste. Rend le choix cliqué.
pub fn list<T: Copy + PartialEq>(
    ui: &mut Ui,
    name: &str,
    help: &str,
    current: (T, &str),
    choices: &[(T, String)],
) -> Option<T> {
    let mut clicked = None;
    row(ui, name, help, |ui| {
        let list = ComboBox::from_id_salt(name).selected_text(current.1);
        let response = dropdown::show(ui, list, |ui| {
            let shown = choices.iter().map(|(value, label)| {
                let choice = ui.selectable_label(*value == current.0, label);
                if choice.clicked() {
                    clicked = Some(*value);
                }
                (choice, label.as_str())
            });
            let shown: Vec<_> = shown.collect();
            first_letter::follow(ui, &shown);
        });
        let response = response.response;
        response.widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, name));
    });
    clicked
}
