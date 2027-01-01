//! La couleur d'une gravité, la même dans la liste et dans le détail (RG-551).

use eframe::egui::{RichText, Ui};

use crate::{
    tools::trivy::{domain::results::report::Severity, themes},
    ui::theme::{self, Color},
};

/// Pour un texte.
pub fn color(ui: &Ui, severity: Severity) -> Color {
    let role = match severity {
        Severity::Critical => themes::CRITICAL,
        Severity::High => themes::HIGH,
        Severity::Medium => themes::MEDIUM,
        Severity::Low => themes::LOW,
        Severity::Unknown => return ui.visuals().weak_text_color(),
    };
    theme::tool_color(ui.visuals(), role)
}

/// Pour un trait ou un point.
pub fn mark(ui: &Ui, severity: Severity) -> Color {
    let role = match severity {
        Severity::Critical => themes::CRITICAL_MARK,
        Severity::High => themes::HIGH_MARK,
        Severity::Medium => themes::MEDIUM_MARK,
        Severity::Low => themes::LOW_MARK,
        Severity::Unknown => return ui.visuals().weak_text_color(),
    };
    theme::tool_color(ui.visuals(), role)
}

pub fn colored(ui: &Ui, severity: Severity, text: String) -> RichText {
    RichText::new(text).color(color(ui, severity))
}
