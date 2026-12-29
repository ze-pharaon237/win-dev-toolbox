//! Le texte d'une notification, le même dans le message et dans la cloche (RG-31, RG-32).

use eframe::egui::{FontSelection, TextFormat, TextStyle, Ui, text::LayoutJob};
use egui_phosphor::regular as icons;

use crate::{
    core::{
        i18n::Language,
        notifications::{Notification, Outcome},
    },
    ui::theme,
};

/// `last_line` : une ligne de plus, qui a l'aspect d'un lien.
pub fn lay_out(
    ui: &Ui,
    notification: &Notification,
    language: Language,
    last_line: Option<&str>,
) -> LayoutJob {
    let visuals = ui.visuals();
    // RG-11 : une icône par état, pas seulement une couleur.
    let (icon, color) = match notification.news.outcome {
        Outcome::Success => (icons::CHECK_CIRCLE, theme::success(visuals)),
        Outcome::Warning => (icons::WARNING, visuals.warn_fg_color),
        Outcome::Error => (icons::X_CIRCLE, visuals.error_fg_color),
    };
    let body = FontSelection::from(TextStyle::Body).resolve(ui.style());
    let mut job = LayoutJob::default();
    let mut add = |text: &str, color| {
        job.append(text, 0.0, TextFormat::simple(body.clone(), color));
    };
    let text = notification.news.text(language);
    add(icon, color);
    add(" ", color);
    add(&text.title, visuals.text_color());
    if !text.detail.is_empty() {
        add("\n", color);
        add(&text.detail, visuals.weak_text_color());
    }
    if let Some(line) = last_line {
        add("\n", color);
        add(line, visuals.hyperlink_color);
    }
    job
}
