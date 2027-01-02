//! Une carte : un fond, une bordure et des coins arrondis (RG-497), et une barre (RG-500).

use eframe::egui::{Frame, Margin, Ui};

use crate::ui::style;

const BAR_PADDING: Margin = Margin::symmetric(10, 6);

/// Le cadre d'une carte. L'appelant choisit sa marge.
pub fn frame(ui: &Ui) -> Frame {
    Frame::new()
        .fill(ui.visuals().window_fill)
        .stroke(ui.visuals().window_stroke)
        .corner_radius(style::CARD_RADIUS)
}

/// RG-712 : un champ posé sur la page, hors d'une carte, garde un fond et une bordure pour se voir.
pub fn use_page_fields(ui: &mut Ui) {
    let visuals = ui.visuals_mut();
    visuals.extreme_bg_color = visuals.window_fill;
    visuals.widgets.inactive.bg_stroke = visuals.window_stroke;
}

/// RG-500 : des éléments sur une ligne, dans une carte de toute la largeur.
pub fn bar<R>(ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> R {
    let card = frame(ui).inner_margin(BAR_PADDING);
    card.show(ui, |ui| {
        ui.set_width(ui.available_width());
        content(ui)
    })
    .inner
}
