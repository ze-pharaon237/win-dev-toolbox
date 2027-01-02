//! La carte d'un outil, sur l'accueil (F-11).

use eframe::egui::{
    CursorIcon, Frame, Label, Margin, Response, RichText, Sense, Ui, UiBuilder, WidgetInfo,
    accesskit::Role, vec2,
};

use crate::{core::i18n::Language, tools::Tool, ui::style};

const CARD_HEIGHT: f32 = 100.0;
const CARD_PADDING: i8 = 18;
const CARD_ICON_SIZE: f32 = 28.0;

/// Une carte entière est cliquable, à la souris comme au clavier.
pub fn show(ui: &mut Ui, tool: &dyn Tool, language: Language, width: f32) -> Response {
    let inner_width = width - 2.0 * f32::from(CARD_PADDING);
    let accent = ui.visuals().selection.bg_fill;
    let response = ui
        .scope_builder(UiBuilder::new().sense(Sense::click()), |ui| {
            let (response, visuals) = (ui.response(), ui.visuals());
            let (fill, edge) = if response.hovered() || response.has_focus() {
                let lit = visuals.widgets.active;
                (lit.weak_bg_fill, lit.bg_stroke)
            } else {
                (visuals.window_fill, visuals.window_stroke)
            };
            Frame::new()
                .fill(fill)
                .stroke(edge)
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
    response.on_hover_cursor(CursorIcon::PointingHand)
}
