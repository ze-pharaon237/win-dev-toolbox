//! Une ligne de la page Réglages (F-10).

use eframe::egui::{
    Align, ComboBox, Layout, Margin, TextStyle, Ui, WidgetInfo, WidgetText, accesskit::Role, vec2,
};

use super::setting_block;
use crate::ui::components::dropdown;
use crate::ui::components::{
    card, first_letter, grouped_choice, number_picker::NumberPicker, switch,
};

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

/// Le contenu d'une ligne, sans sa carte.
pub fn line(ui: &mut Ui, name: WidgetText, help: &str, content: impl FnOnce(&mut Ui)) {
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

/// Une ligne dont la réponse est oui ou non (RG-695). Rend la nouvelle réponse après un clic.
pub fn on_off(ui: &mut Ui, name: &str, help: &str, is_on: bool) -> Option<bool> {
    let mut clicked = None;
    row(ui, name, help, |ui| clicked = switch::show(ui, name, is_on));
    clicked
}

/// Une ligne avec un nombre (RG-696). Rend la nouvelle valeur, si elle change.
pub fn number(ui: &mut Ui, name: &str, help: &str, picker: NumberPicker<'_>) -> Option<u32> {
    let mut chosen = None;
    row(ui, name, help, |ui| chosen = picker.show(ui, name));
    chosen
}

/// Une ligne avec plusieurs choix (RG-698). Rend celui qui est cliqué, s'il change.
pub fn choices<'a, T: Copy + PartialEq>(
    ui: &mut Ui,
    name: &str,
    help: &str,
    current: T,
    choices: impl IntoIterator<Item = (T, &'a str)>,
) -> Option<T> {
    let mut clicked = None;
    row(ui, name, help, |ui| {
        let choices: Vec<_> = choices.into_iter().collect();
        let is_enabled = ui.is_enabled();
        clicked = grouped_choice::show(ui, current, &choices, is_enabled);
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
