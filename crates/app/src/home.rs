//! L'écran d'accueil, avec la liste des outils (F-11).

use eframe::egui::{
    Frame, Label, Margin, Response, RichText, Sense, Ui, UiBuilder, WidgetInfo, accesskit::Role,
    vec2,
};

use crate::{app::View, i18n::Language, style, tools::Tool};

/// En dessous de cette largeur, une carte passe à la ligne.
const MIN_CARD_WIDTH: f32 = 270.0;
const CARD_HEIGHT: f32 = 100.0;
const CARD_PADDING: i8 = 18;
const CARD_GAP: f32 = 12.0;
const CARD_ICON_SIZE: f32 = 28.0;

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
                if card(ui, tool.as_ref(), language, width).clicked() {
                    *view = View::Tool(row * per_row + column);
                }
            }
        });
    }
}

/// Une carte entière est cliquable, à la souris comme au clavier.
fn card(ui: &mut Ui, tool: &dyn Tool, language: Language, width: f32) -> Response {
    let inner_width = width - 2.0 * f32::from(CARD_PADDING);
    let accent = ui.visuals().selection.bg_fill;
    let response = ui
        .scope_builder(UiBuilder::new().sense(Sense::click()), |ui| {
            let visuals = *ui.style().interact(&ui.response());
            Frame::new()
                .fill(visuals.weak_bg_fill)
                .stroke(visuals.bg_stroke)
                .corner_radius(style::CARD_RADIUS)
                .inner_margin(Margin::same(CARD_PADDING))
                .show(ui, |ui| {
                    ui.set_min_size(vec2(inner_width, CARD_HEIGHT));
                    ui.set_max_width(inner_width);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 6.0;
                        for text in [
                            RichText::new(tool.icon())
                                .size(CARD_ICON_SIZE)
                                .color(accent),
                            RichText::new(tool.name(language)).size(style::SECTION_TITLE_SIZE),
                            RichText::new(tool.description(language)).weak(),
                        ] {
                            // Non sélectionnable : sinon le texte prendrait le clic.
                            ui.add(Label::new(text).selectable(false).wrap());
                        }
                    });
                });
        })
        .response;
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, tool.name(language)));
    response
}
