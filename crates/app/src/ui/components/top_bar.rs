//! La barre du haut d'un outil : un seul cadre, et un trait fin entre ses parties (RG-719, RG-722).

use eframe::egui::{Align, Layout, Margin, Sense, Stroke, StrokeKind, Ui, vec2};

use super::{block, card, text_field};
use crate::ui::{style, theme::NO_FILL};

const PADDING: Margin = Margin::symmetric(10, 5);
const SEPARATOR_HEIGHT: f32 = 24.0;
/// En plus de l'espace habituel entre deux éléments.
const SEPARATOR_GAP: f32 = 2.0;

/// Dedans, un bouton n'a pas de fond, sauf sous la souris. La bordure de la barre change de couleur quand un
/// de ses champs a le clavier.
pub fn show<R>(ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> R {
    let shown = card::frame(ui).inner_margin(PADDING).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.visuals_mut().widgets.inactive.weak_bg_fill = NO_FILL;
        content(ui)
    });
    let area = shown.response.rect;
    if block::has_keyboard(ui, area) {
        let edge = ui.visuals().widgets.active.bg_stroke;
        ui.painter()
            .rect_stroke(area, style::CARD_RADIUS, edge, StrokeKind::Inside);
    }
    shown.inner
}

/// Une ligne de la barre, de la hauteur d'un champ.
pub fn line<R>(ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> R {
    let size = vec2(ui.available_width(), text_field::line_height(ui));
    ui.allocate_ui_with_layout(size, Layout::left_to_right(Align::Center), content)
        .inner
}

/// Un champ posé directement sur la barre : ni fond ni bordure.
pub fn field<R>(ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> R {
    ui.scope(|ui| {
        let visuals = ui.visuals_mut();
        visuals.extreme_bg_color = NO_FILL;
        visuals.widgets.active.bg_stroke = Stroke::NONE;
        content(ui)
    })
    .inner
}

pub fn separator(ui: &mut Ui) {
    let size = vec2(1.0 + 2.0 * SEPARATOR_GAP, SEPARATOR_HEIGHT);
    let (area, _) = ui.allocate_exact_size(size, Sense::hover());
    let edge = ui.visuals().window_stroke;
    ui.painter().vline(area.center().x, area.y_range(), edge);
}
