//! Une ligne de la page Réglages (F-10).

use eframe::egui::{
    Align, Button, ComboBox, Layout, TextStyle, Ui, WidgetInfo, WidgetText, accesskit::Role, vec2,
};

use super::setting_card;
use crate::ui::components::dropdown;
use crate::ui::components::{
    card, first_letter, grouped_choice, number_picker::NumberPicker, switch,
};

const LINE_GAP: f32 = 2.0;

/// Une ligne : le nom et l'aide à gauche, `content` à droite. Seule, elle a sa carte. Dans une carte
/// partagée, un trait la sépare de la précédente (RG-496).
pub fn row(ui: &mut Ui, name: &str, help: &str, content: impl FnOnce(&mut Ui)) {
    styled_row(ui, name.into(), help, content);
}

/// La même, avec un nom qui a sa mise en forme. Sans aide si elle est vide.
pub fn styled_row(ui: &mut Ui, name: WidgetText, help: &str, content: impl FnOnce(&mut Ui)) {
    if setting_card::is_inside(ui) {
        setting_card::separate(ui);
        line(ui, name, help, content);
    } else {
        setting_card::show(ui, |ui| line(ui, name, help, content));
    }
}

/// Le contenu d'une ligne, sans sa carte.
pub fn line(ui: &mut Ui, name: WidgetText, help: &str, content: impl FnOnce(&mut Ui)) {
    let lines = 2.0 * ui.text_style_height(&TextStyle::Body) + LINE_GAP;
    let size = vec2(ui.available_width(), lines);
    // De droite à gauche : l'aide passe à la ligne dans ce que `content` lui laisse.
    ui.allocate_ui_with_layout(size, Layout::right_to_left(Align::Center), |ui| {
        content(ui);
        ui.with_layout(Layout::top_down(Align::Min), |ui| {
            name_and_help(ui, name, help);
        });
    });
}

fn name_and_help(ui: &mut Ui, name: WidgetText, help: &str) {
    ui.spacing_mut().item_spacing.y = LINE_GAP;
    ui.label(name);
    if !help.is_empty() {
        ui.weak(help);
    }
}

/// Un réglage dont la réponse est oui ou non (RG-695), posé sur la page : l'interrupteur, puis le nom et
/// l'aide (RG-743). Rend la nouvelle réponse après un clic.
pub fn on_off(ui: &mut Ui, name: &str, help: &str, is_on: bool) -> Option<bool> {
    // L'interrupteur a la hauteur d'un bouton : le nom est au milieu de cette hauteur, comme lui.
    let space = (ui.spacing().interact_size.y - ui.text_style_height(&TextStyle::Body)) / 2.0;
    let line = ui.horizontal_top(|ui| {
        let clicked = switch::show(ui, name, is_on);
        ui.vertical(|ui| {
            ui.add_space(space);
            name_and_help(ui, name.into(), help);
        });
        clicked
    });
    line.inner
}

/// RG-747 : remet la valeur de départ. Grisé si c'est déjà elle. `name` : celui du réglage, pour un lecteur
/// d'écran. Rend vrai après un clic.
pub fn default_button(ui: &mut Ui, by_default: &str, name: &str, is_default: bool) -> bool {
    let button = ui.add_enabled(!is_default, Button::new(by_default));
    let label = format!("{by_default} : {name}");
    button.widget_info(|| WidgetInfo::labeled(Role::Button, !is_default, label.as_str()));
    button.clicked()
}

/// Une ligne avec un nombre (RG-696). Rend la nouvelle valeur, si elle change.
pub fn number(ui: &mut Ui, name: &str, help: &str, picker: NumberPicker<'_>) -> Option<u32> {
    let mut chosen = None;
    row(ui, name, help, |ui| chosen = picker.show(ui, name));
    chosen
}

/// Une ligne avec plusieurs choix (RG-698). Rend celui qui est cliqué, s'il change. RG-745 : hors d'une carte
/// partagée, un réglage à deux réponses est posé sur la page, ses réponses à droite.
pub fn choices<'a, T: Copy + PartialEq>(
    ui: &mut Ui,
    name: &str,
    help: &str,
    current: T,
    choices: impl IntoIterator<Item = (T, &'a str)>,
) -> Option<T> {
    let choices: Vec<_> = choices.into_iter().collect();
    let is_enabled = ui.is_enabled();
    let show_choices = |ui: &mut Ui| grouped_choice::show(ui, current, &choices, is_enabled);
    let mut clicked = None;
    if choices.len() == 2 && !setting_card::is_inside(ui) {
        line(ui, name.into(), help, |ui| {
            // Le fond ordinaire des choix est celui de la page : leur cadre ne s'y verrait pas.
            card::use_page_fields(ui);
            clicked = show_choices(ui);
        });
        return clicked;
    }
    row(ui, name, help, |ui| clicked = show_choices(ui));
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
        clicked = show_list(ui, name, current, choices);
    });
    clicked
}

/// La même, avec « Par défaut » (RG-747). `default` : la valeur de départ et le texte du bouton.
pub fn list_with_default<T: Copy + PartialEq>(
    ui: &mut Ui,
    name: &str,
    help: &str,
    current: T,
    choices: &[(T, String)],
    default: (T, &str),
) -> Option<T> {
    let shown = choices.iter().find(|(value, _)| *value == current);
    let shown = shown.map_or("", |(_, label)| label);
    let mut clicked = None;
    row(ui, name, help, |ui| {
        // De droite à gauche.
        let is_reset = default_button(ui, default.1, name, current == default.0);
        clicked = show_list(ui, name, (current, shown), choices);
        if is_reset {
            clicked = Some(default.0);
        }
    });
    clicked
}

fn show_list<T: Copy + PartialEq>(
    ui: &mut Ui,
    name: &str,
    current: (T, &str),
    choices: &[(T, String)],
) -> Option<T> {
    let mut clicked = None;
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
    let is_enabled = ui.is_enabled();
    let response = response.response;
    response.widget_info(|| WidgetInfo::labeled(Role::ComboBox, is_enabled, name));
    clicked
}
