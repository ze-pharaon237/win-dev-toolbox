//! Un bloc de réglages : un titre, puis ses lignes dans une même carte (ADR 0052, RG-496).

use eframe::egui::{Frame, Margin, RichText, Ui, UiBuilder, UiStackInfo};

use crate::ui::style;

const PADDING: Margin = Margin::symmetric(16, 12);
/// Posée sur le bloc : une ligne sait ainsi qu'elle est dedans, et ne dessine pas sa propre carte.
const TAG: &str = "setting_block";

pub fn show<R>(ui: &mut Ui, title: &str, content: impl FnOnce(&mut Ui) -> R) -> R {
    ui.label(RichText::new(title).size(style::SECTION_TITLE_SIZE));
    let card = Frame::new()
        .fill(ui.visuals().window_fill)
        .stroke(ui.visuals().window_stroke)
        .corner_radius(style::CARD_RADIUS)
        .inner_margin(PADDING);
    let shown = card.show(ui, |ui| {
        ui.set_width(ui.available_width());
        let tagged = UiBuilder::new().ui_stack_info(UiStackInfo::default().with_tag(TAG));
        ui.scope_builder(tagged, content).inner
    });
    // L'espace avant le bloc suivant.
    ui.add_space(style::SECTION_SPACING);
    shown.inner
}

/// Vrai si `ui` est l'intérieur d'un bloc.
pub fn is_inside(ui: &Ui) -> bool {
    ui.stack().tags().contains(TAG)
}

/// Le trait entre deux lignes d'un bloc. Rien avant la première.
pub fn separate(ui: &mut Ui) {
    if ui.min_rect().height() > 0.0 {
        ui.separator();
    }
}
