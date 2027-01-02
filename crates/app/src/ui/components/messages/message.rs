//! Les messages affichés dans un outil (F-04) : ce qui s'est passé et quoi faire (RG-16).
//! RG-15 : un message ne cite jamais le texte saisi.

use eframe::egui::{CursorIcon, Label, RichText, Sense, Ui, WidgetInfo, accesskit::Role};
use egui_phosphor::regular as icons;

use crate::ui::{style, theme};

/// Toujours une icône et un texte, jamais seulement une couleur.
pub fn error(ui: &mut Ui, text: &str) {
    let color = ui.visuals().error_fg_color;
    row(
        ui,
        filled(icons::X_CIRCLE).color(color),
        RichText::new(text).color(color),
    );
}

/// Une erreur qui mène à l'endroit où la corriger. Rend vrai si on a cliqué.
pub fn error_link(ui: &mut Ui, text: &str) -> bool {
    let color = ui.visuals().error_fg_color;
    let is_clicked = ui.horizontal_top(|ui| {
        ui.label(filled(icons::X_CIRCLE).color(color));
        let shown = RichText::new(text).color(color).underline();
        let response = ui.add(Label::new(shown).wrap().sense(Sense::click()));
        response.widget_info(|| WidgetInfo::labeled(Role::Link, true, text));
        response.on_hover_cursor(CursorIcon::PointingHand).clicked()
    });
    is_clicked.inner
}

pub fn warning(ui: &mut Ui, text: &str) {
    let color = ui.visuals().warn_fg_color;
    row(
        ui,
        filled(icons::WARNING).color(color),
        RichText::new(text).color(color),
    );
}

pub fn success(ui: &mut Ui, text: &str) {
    let color = theme::success(ui.visuals());
    row(
        ui,
        filled(icons::CHECK_CIRCLE).color(color),
        RichText::new(text).color(color),
    );
}

pub fn info(ui: &mut Ui, text: &str) {
    row(
        ui,
        RichText::new(icons::INFO).weak(),
        RichText::new(text).weak(),
    );
}

/// RG-714
fn filled(icon: &str) -> RichText {
    RichText::new(icon).family(style::filled_icons())
}

fn row(ui: &mut Ui, icon: RichText, text: RichText) {
    ui.horizontal_top(|ui| {
        ui.label(icon);
        // Un long message passe à la ligne.
        ui.add(Label::new(text).wrap());
    });
}
