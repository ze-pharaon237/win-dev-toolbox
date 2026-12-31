//! La couleur d'une gravité, la même dans la liste et dans le détail (RG-551).

use eframe::egui::{RichText, Ui};

use crate::{
    tools::trivy::domain::results::report::Severity,
    ui::theme::{self, Color},
};

/// Pour un texte.
pub fn color(ui: &Ui, severity: Severity) -> Color {
    let colors = theme::severity(ui.visuals());
    match severity {
        Severity::Critical => colors.critical,
        Severity::High => colors.high,
        Severity::Medium => colors.medium,
        Severity::Low => colors.low,
        Severity::Unknown => ui.visuals().weak_text_color(),
    }
}

/// Pour un trait ou un point.
pub fn mark(ui: &Ui, severity: Severity) -> Color {
    let colors = theme::severity(ui.visuals());
    match severity {
        Severity::Critical => colors.critical_mark,
        Severity::High => colors.high_mark,
        Severity::Medium => colors.medium_mark,
        Severity::Low => colors.low_mark,
        Severity::Unknown => ui.visuals().weak_text_color(),
    }
}

pub fn colored(ui: &Ui, severity: Severity, text: String) -> RichText {
    RichText::new(text).color(color(ui, severity))
}
