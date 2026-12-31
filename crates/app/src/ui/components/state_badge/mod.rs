//! Un état dans une pastille arrondie, à la couleur de sa gravité (RG-160).

use eframe::egui::{
    Response, Sense, Stroke, StrokeKind, TextStyle, Ui, WidgetInfo, accesskit::Role, vec2,
};

use crate::ui::theme;

#[cfg(test)]
#[path = "state_badge_test.rs"]
mod state_badge_test;

/// Entre le texte et le bord, à gauche et à droite, puis en haut et en bas.
const PADDING_X: f32 = 10.0;
const PADDING_Y: f32 = 3.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Good,
    Neutral,
    Warning,
    Bad,
    /// L'état n'est pas encore connu.
    Pending,
}

/// Toujours une icône et un texte, jamais seulement une couleur. La pastille passe entière à la
/// ligne si la place manque.
pub fn show(ui: &mut Ui, tone: Tone, icon: &str, text: &str) -> Response {
    let visuals = ui.visuals();
    let color = match tone {
        Tone::Good => theme::success(visuals),
        Tone::Neutral => visuals.hyperlink_color,
        Tone::Warning => visuals.warn_fg_color,
        Tone::Bad => visuals.error_fg_color,
        Tone::Pending => visuals.weak_text_color(),
    };
    let text = format!("{icon} {text}");
    let font = TextStyle::Body.resolve(ui.style());
    let galley = ui.painter().layout_no_wrap(text.clone(), font, color);
    let padding = vec2(PADDING_X, PADDING_Y);
    let (rect, response) = ui.allocate_exact_size(galley.size() + 2.0 * padding, Sense::hover());
    // Pour les lecteurs d'écran : un texte dessiné à la main n'est pas annoncé sans cela.
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, &text));
    let painter = ui.painter();
    let radius = rect.height() / 2.0;
    painter.rect_stroke(rect, radius, Stroke::new(1.0, color), StrokeKind::Inside);
    painter.galley(rect.min + padding, galley, color);
    response
}
