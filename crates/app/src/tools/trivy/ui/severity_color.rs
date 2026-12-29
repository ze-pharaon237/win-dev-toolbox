//! La couleur d'une gravité, la même dans la liste et dans le détail.

use eframe::egui::{RichText, Ui};

use crate::{tools::trivy::domain::report::Severity, ui::theme::Color};

pub fn color(ui: &Ui, severity: Severity) -> Color {
    let visuals = ui.visuals();
    match severity {
        Severity::Critical => visuals.error_fg_color,
        Severity::High => visuals.warn_fg_color,
        Severity::Medium => visuals.text_color(),
        Severity::Low | Severity::Unknown => visuals.weak_text_color(),
    }
}

pub fn colored(ui: &Ui, severity: Severity, text: String) -> RichText {
    RichText::new(text).color(color(ui, severity))
}
