//! Une barre de saisie : une icône, un champ sur une ligne et ses boutons dans un seul cadre (RG-699).

use eframe::egui::{
    Align, Align2, FontId, Id, Layout, Response, Sense, Stroke, StrokeKind, TextEdit, Ui,
    UiBuilder, WidgetInfo, accesskit::Role, vec2,
};
use egui_phosphor::regular as icons;

use super::{block, buttons::icon_button, line_field, top_bar};
use crate::ui::theme::NO_FILL;

#[cfg(test)]
#[path = "input_bar_test.rs"]
mod input_bar_test;

pub const HEIGHT: f32 = 34.0;
const PADDING_X: f32 = 10.0;
const PADDING_Y: f32 = 2.0;
const RADIUS: u8 = 7;
const ICON_SIZE: f32 = 17.0;
/// La place de la croix, gardée même sans elle : le champ ne change pas de largeur.
const CLEAR_WIDTH: f32 = 26.0;

/// `content` ajoute le champ, avec [`field`], puis ses boutons. Hors d'une carte, appeler avant
/// `card::use_page_fields`. La bordure change quand le clavier est dans la barre.
pub fn show<R>(ui: &mut Ui, width: f32, icon: &str, content: impl FnOnce(&mut Ui) -> R) -> R {
    let size = vec2(width.min(ui.available_width()), HEIGHT);
    let (area, _) = ui.allocate_exact_size(size, Sense::hover());
    let visuals = ui.visuals();
    let edge = if block::has_keyboard(ui, area) {
        visuals.widgets.active.bg_stroke
    } else {
        visuals.widgets.inactive.bg_stroke
    };
    let fill = visuals.extreme_bg_color;
    ui.painter()
        .rect(area, RADIUS, fill, edge, StrokeKind::Inside);

    let inside = UiBuilder::new()
        .id_salt("input_bar")
        .max_rect(area.shrink2(vec2(PADDING_X, PADDING_Y)))
        .layout(Layout::left_to_right(Align::Center));
    let mut inside = ui.new_child(inside);
    // Un bouton n'a pas de fond, sauf sous la souris (RG-712).
    let look = &mut inside.visuals_mut().widgets.inactive;
    look.weak_bg_fill = NO_FILL;
    look.bg_stroke = Stroke::new(1.0, NO_FILL);
    let (place, _) = inside.allocate_exact_size(vec2(ICON_SIZE, ICON_SIZE), Sense::hover());
    let (font, color) = (
        FontId::proportional(ICON_SIZE),
        inside.visuals().weak_text_color(),
    );
    let center = Align2::CENTER_CENTER;
    inside
        .painter()
        .text(place.center(), center, icon, font, color);
    content(&mut inside)
}

/// Le champ : ni fond ni bordure, ce sont ceux de la barre.
pub fn field(ui: &mut Ui, field: TextEdit<'_>) -> Response {
    top_bar::field(ui, |ui| line_field::add(ui, field))
}

/// Une recherche, et une croix qui l'efface dès qu'il y a un texte.
pub struct SearchBar<'a> {
    pub id: Id,
    pub width: f32,
    pub name: &'a str,
    /// Le nom de la croix.
    pub clear: &'a str,
    pub most_chars: usize,
}

impl SearchBar<'_> {
    pub fn show(self, ui: &mut Ui, text: &mut String) -> Response {
        show(ui, self.width, icons::MAGNIFYING_GLASS, |ui| {
            let room = ui.available_width() - CLEAR_WIDTH - ui.spacing().item_spacing.x;
            let searched = TextEdit::singleline(text)
                .id(self.id)
                .hint_text(self.name)
                .char_limit(self.most_chars)
                .desired_width(room);
            let mut response = field(ui, searched);
            response.widget_info(|| WidgetInfo::labeled(Role::SearchInput, true, self.name));
            if !text.is_empty() && icon_button::discreet(ui, icons::X, self.clear) {
                text.clear();
                response.mark_changed();
                response.request_focus();
            }
            response
        })
    }
}
