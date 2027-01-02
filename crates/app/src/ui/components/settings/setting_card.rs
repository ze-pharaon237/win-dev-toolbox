//! La carte que partagent les lignes d'un même sujet (RG-496, RG-743). Un interrupteur n'y va pas : il est
//! posé sur la page.

use eframe::egui::{Frame, Margin, Ui, UiBuilder, UiStackInfo};

use crate::ui::components::{card, switch};

const PADDING: Margin = Margin::symmetric(16, 12);
/// Posée sur la carte : une ligne sait ainsi qu'elle est dedans, et ne dessine pas la sienne.
const TAG: &str = "setting_card";

pub fn show<R>(ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> R {
    let card = card::frame(ui).inner_margin(PADDING);
    let shown = card.show(ui, |ui| {
        ui.set_width(ui.available_width());
        let tagged = UiBuilder::new().ui_stack_info(UiStackInfo::default().with_tag(TAG));
        ui.scope_builder(tagged, content).inner
    });
    shown.inner
}

/// La carte des réglages qui dépendent d'un interrupteur : sous son nom, et grisée s'il est éteint.
pub fn show_under_switch<R>(ui: &mut Ui, is_on: bool, content: impl FnOnce(&mut Ui) -> R) -> R {
    let mut left = Margin::ZERO;
    left.left = switch::WIDTH as i8 + ui.spacing().item_spacing.x as i8;
    let shifted = Frame::new().outer_margin(left);
    let shown = shifted.show(ui, |ui| {
        show(ui, |ui| ui.add_enabled_ui(is_on, content).inner)
    });
    shown.inner
}

/// Vrai si `ui` est à l'intérieur d'une carte, même dans un sous-groupe, comme des lignes grisées.
pub fn is_inside(ui: &Ui) -> bool {
    ui.stack().iter().any(|outer| outer.tags().contains(TAG))
}

/// Le trait entre deux lignes d'une carte. Rien avant la première.
pub fn separate(ui: &mut Ui) {
    if ui.min_rect().height() > 0.0 {
        ui.separator();
    }
}
