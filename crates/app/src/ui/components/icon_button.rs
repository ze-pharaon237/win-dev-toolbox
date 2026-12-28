//! Un bouton qui n'affiche qu'une icône (RG-151).

use eframe::egui::{Button, Ui, WidgetInfo, accesskit::Role};

/// Une icône, et son nom au survol. Le bloc distingue deux boutons du même nom pour un
/// lecteur d'écran.
pub fn show(ui: &mut Ui, icon: &str, text: &str, block: Option<&str>, is_enabled: bool) -> bool {
    let response = ui.add_enabled(is_enabled, Button::new(icon).small());
    let name = match block {
        Some(block) => format!("{text} : {block}"),
        None => text.to_owned(),
    };
    response.widget_info(|| WidgetInfo::labeled(Role::Button, is_enabled, &name));
    response.on_hover_text(text).clicked()
}
