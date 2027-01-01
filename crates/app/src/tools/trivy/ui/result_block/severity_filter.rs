//! Le filtre par gravité au-dessus du détail (RG-272, RG-560).

use eframe::egui::{Button, CornerRadius, RichText, Ui, WidgetInfo, accesskit::Role};

use crate::{
    tools::trivy::{
        domain::results::{
            library_groups::SeverityFilter,
            report::{Severity, Summary},
        },
        texts::Texts,
        ui::severity_color,
    },
    ui::components::buttons::text_button,
};

/// Le trait à gauche d'un bouton.
const EDGE_WIDTH: f32 = 4.0;

/// Rend la gravité cliquée. Un texte barré, et pas seulement une couleur, montre qu'elle est masquée.
pub fn show(
    ui: &mut Ui,
    texts: &Texts,
    summary: &Summary,
    filter: &SeverityFilter,
) -> Option<Severity> {
    let mut clicked = None;
    for (severity, name) in buttons(texts, summary) {
        let count = summary.count(severity);
        let is_shown = filter.shows(severity);
        let text = if is_shown {
            severity_color::colored(ui, severity, name.clone())
        } else {
            RichText::new(&name).weak().strikethrough()
        };
        let response = ui.add_enabled(count > 0, Button::new(text));
        response.widget_info(|| WidgetInfo::selected(Role::Button, count > 0, is_shown, &name));
        let edge = if is_shown && count > 0 {
            severity_color::mark(ui, severity)
        } else {
            ui.visuals().window_stroke.color
        };
        let radius = ui.visuals().widgets.inactive.corner_radius;
        let radius = CornerRadius {
            ne: 0,
            se: 0,
            ..radius
        };
        let line = response.rect.with_max_x(response.rect.left() + EDGE_WIDTH);
        ui.painter().rect_filled(line, radius, edge);
        if response.clicked() {
            clicked = Some(severity);
        }
    }
    clicked
}

/// La place de tous les boutons.
pub fn width(ui: &Ui, texts: &Texts, summary: &Summary) -> f32 {
    let buttons = buttons(texts, summary);
    buttons.map(|(_, name)| text_button::width(ui, &name)).sum()
}

fn buttons(texts: &Texts, summary: &Summary) -> impl Iterator<Item = (Severity, String)> {
    let all = Severity::FROM_WORST.into_iter();
    // Trivy donne presque toujours une gravité.
    let all = all.filter(|&one| one != Severity::Unknown || summary.count(one) > 0);
    all.map(|one| {
        let name = format!("{} {}", texts.severity_name(one), summary.count(one));
        (one, name)
    })
}
