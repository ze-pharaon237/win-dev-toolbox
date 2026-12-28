//! L'écran d'accueil, avec la liste des outils (F-11).

use eframe::egui::{Ui, vec2};

use crate::{
    app::View,
    core::i18n::Language,
    tools::Tool,
    ui::{components::tool_card, style},
};

/// En dessous de cette largeur, une carte passe à la ligne.
const MIN_CARD_WIDTH: f32 = 270.0;
const CARD_GAP: f32 = 12.0;

pub fn show(ui: &mut Ui, view: &mut View, tools: &[Box<dyn Tool>], language: Language) {
    let texts = &language.texts().home;
    ui.heading(&texts.title);
    ui.add_space(style::SECTION_SPACING);
    if tools.is_empty() {
        ui.weak(&texts.no_tools);
        return;
    }
    // RG-04 : autant de cartes par ligne que la largeur le permet, aucune ne dépasse.
    let available = ui.available_width();
    let per_row = (((available + CARD_GAP) / (MIN_CARD_WIDTH + CARD_GAP)) as usize).max(1);
    let width = ((available + CARD_GAP) / per_row as f32 - CARD_GAP).floor();
    ui.spacing_mut().item_spacing = vec2(CARD_GAP, CARD_GAP);
    for (row, tools) in tools.chunks(per_row).enumerate() {
        ui.horizontal(|ui| {
            for (column, tool) in tools.iter().enumerate() {
                if tool_card::show(ui, tool.as_ref(), language, width).clicked() {
                    *view = View::Tool(row * per_row + column);
                }
            }
        });
    }
}
