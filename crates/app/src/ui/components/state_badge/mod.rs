//! Un état avec une icône pleine, à la couleur de sa gravité (RG-160, RG-714).

use eframe::egui::{
    Align, FontId, Response, Sense, TextFormat, TextStyle, Ui, WidgetInfo,
    accesskit::Role,
    text::{LayoutJob, TextWrapping},
    vec2,
};

use crate::ui::{style, theme};

#[cfg(test)]
#[path = "state_badge_test.rs"]
mod state_badge_test;

/// Entre le texte et le bord, à gauche et à droite, puis en haut et en bas.
const PADDING_X: f32 = 2.0;
const PADDING_Y: f32 = 3.0;
const ICON_GAP: f32 = 6.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Good,
    Neutral,
    Warning,
    Bad,
    /// L'état n'est pas encore connu.
    Pending,
}

/// Toujours une icône et un texte, jamais seulement une couleur. Il passe entier à la
/// ligne si la place manque.
pub fn show(ui: &mut Ui, tone: Tone, icon: &str, text: &str) -> Response {
    add(ui, tone, icon, text, f32::INFINITY)
}

/// RG-716 : coupé par « … » si la place manque, et entier au survol.
pub fn show_cut(ui: &mut Ui, tone: Tone, icon: &str, text: &str) -> Response {
    let most = (ui.available_width() - 2.0 * PADDING_X).max(0.0);
    add(ui, tone, icon, text, most).on_hover_text(text)
}

fn add(ui: &mut Ui, tone: Tone, icon: &str, text: &str, most: f32) -> Response {
    let visuals = ui.visuals();
    let color = match tone {
        Tone::Good => theme::success(visuals),
        Tone::Neutral => visuals.hyperlink_color,
        Tone::Warning => visuals.warn_fg_color,
        Tone::Bad => visuals.error_fg_color,
        Tone::Pending => visuals.weak_text_color(),
    };
    let font = TextStyle::Body.resolve(ui.style());
    let filled = FontId::new(font.size + 2.0, style::filled_icons());
    let mut job = LayoutJob::default();
    if most.is_finite() {
        job.wrap = TextWrapping::truncate_at_width(most);
    }
    // L'icône est plus grande : au milieu du texte, et non posée sur la même ligne.
    let format = TextFormat {
        valign: Align::Center,
        ..TextFormat::simple(filled, color)
    };
    job.append(icon, 0.0, format);
    job.append(text, ICON_GAP, TextFormat::simple(font, color));
    let galley = ui.painter().layout_job(job);
    let text = format!("{icon} {text}");
    let padding = vec2(PADDING_X, PADDING_Y);
    let (rect, response) = ui.allocate_exact_size(galley.size() + 2.0 * padding, Sense::hover());
    // Pour les lecteurs d'écran : un texte dessiné à la main n'est pas annoncé sans cela.
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, &text));
    ui.painter().galley(rect.min + padding, galley, color);
    response
}
