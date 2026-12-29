//! Le filtre par gravité au-dessus du détail (RG-272), et ce que corrige la version proposée (RG-309).

use eframe::egui::{Button, RichText, Ui, WidgetInfo, accesskit::Role};
use egui_phosphor::regular as icons;

use super::severity_color;
use crate::tools::trivy::{
    domain::{
        library_groups::{FixScope, SeverityFilter},
        report::{Severity, Summary},
    },
    texts::Texts,
};

/// Rend la gravité cliquée. Un œil barré, et pas seulement une couleur, montre qu'elle est masquée.
pub fn show(
    ui: &mut Ui,
    texts: &Texts,
    summary: &Summary,
    filter: &SeverityFilter,
) -> Option<Severity> {
    let mut clicked = None;
    for severity in Severity::FROM_WORST {
        let count = summary.count(severity);
        // Trivy donne presque toujours une gravité.
        if severity == Severity::Unknown && count == 0 {
            continue;
        }
        let is_shown = filter.shows(severity);
        let name = format!("{} {count}", texts.severity_name(severity));
        let icon = if is_shown {
            icons::EYE
        } else {
            icons::EYE_SLASH
        };
        let text = format!("{icon} {name}");
        let text = if is_shown {
            severity_color::colored(ui, severity, text)
        } else {
            RichText::new(text).weak()
        };
        let response = ui.add_enabled(count > 0, Button::new(text));
        response.widget_info(|| WidgetInfo::selected(Role::Button, count > 0, is_shown, &name));
        if response.clicked() {
            clicked = Some(severity);
        }
    }
    clicked
}

/// RG-309
pub fn show_help(ui: &mut Ui, texts: &Texts, scope: FixScope) {
    let text = match scope {
        FixScope::Visible => &texts.fixes_visible_help,
        FixScope::All => &texts.fixes_all_help,
    };
    ui.weak(text);
}
