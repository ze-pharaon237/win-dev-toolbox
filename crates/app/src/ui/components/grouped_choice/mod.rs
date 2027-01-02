//! Des choix groupés : de deux à cinq réponses dans un seul cadre, et celle choisie mise en valeur (RG-698).

use eframe::egui::{
    CursorIcon, FontId, Rect, Sense, StrokeKind, TextStyle, Ui, WidgetInfo, accesskit::Role, pos2,
    vec2,
};

#[cfg(test)]
#[path = "grouped_choice_test.rs"]
mod grouped_choice_test;

const HEIGHT: f32 = 30.0;
/// Entre le cadre et la réponse choisie.
const INSET: f32 = 2.0;
/// De chaque côté d'un texte.
const PADDING: f32 = 10.0;
const RADIUS: u8 = 7;
const CHOICE_RADIUS: u8 = 5;

/// Rend la réponse cliquée, si elle change.
pub fn show<T: Copy + PartialEq>(
    ui: &mut Ui,
    current: T,
    choices: &[(T, &str)],
    is_enabled: bool,
) -> Option<T> {
    let mut chosen = None;
    ui.add_enabled_ui(is_enabled, |ui| {
        let size = vec2(width(ui, choices.iter().map(|(_, text)| *text)), HEIGHT);
        let (area, frame) = ui.allocate_exact_size(size, Sense::hover());
        let fill = ui.visuals().extreme_bg_color;
        ui.painter().rect_filled(area, RADIUS, fill);
        let inside = area.shrink(INSET);
        let mut left = inside.left();
        for (index, (choice, text)) in choices.iter().enumerate() {
            let right = left + text_width(ui, text) + 2.0 * PADDING;
            let place = Rect::from_min_max(pos2(left, inside.top()), pos2(right, inside.bottom()));
            left = right;
            let response = ui.interact(place, frame.id.with(index), Sense::click());
            let response = response.on_hover_cursor(CursorIcon::PointingHand);
            let is_current = *choice == current;
            response.widget_info(|| {
                WidgetInfo::selected(Role::RadioButton, is_enabled, is_current, *text)
            });
            let visuals = ui.visuals();
            let color = if is_current || response.hovered() {
                visuals.text_color()
            } else {
                visuals.weak_text_color()
            };
            if is_current {
                let fill = visuals.widgets.hovered.weak_bg_fill;
                ui.painter().rect_filled(place, CHOICE_RADIUS, fill);
            }
            if response.has_focus() {
                let edge = visuals.widgets.active.bg_stroke;
                ui.painter()
                    .rect_stroke(place, CHOICE_RADIUS, edge, StrokeKind::Inside);
            }
            let galley = ui
                .painter()
                .layout_no_wrap((*text).to_owned(), font(ui), color);
            let at = place.center() - galley.size() / 2.0;
            ui.painter().galley(at, galley, color);
            if response.clicked() && !is_current {
                chosen = Some(*choice);
            }
        }
    });
    chosen
}

pub fn width<'a>(ui: &Ui, texts: impl Iterator<Item = &'a str>) -> f32 {
    let texts = texts.map(|text| text_width(ui, text) + 2.0 * PADDING);
    texts.sum::<f32>() + 2.0 * INSET
}

fn text_width(ui: &Ui, text: &str) -> f32 {
    let color = ui.visuals().text_color();
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font(ui), color);
    galley.size().x.ceil()
}

fn font(ui: &Ui) -> FontId {
    TextStyle::Button.resolve(ui.style())
}
