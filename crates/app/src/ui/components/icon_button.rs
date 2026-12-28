//! Un bouton qui n'affiche qu'une icône (RG-151).

use eframe::egui::{Button, Ui, WidgetInfo, accesskit::Role};

const DISCREET_PADDING: f32 = 4.0;

/// Une icône, et son nom au survol. Le bloc distingue deux boutons du même nom pour un
/// lecteur d'écran.
pub fn show(ui: &mut Ui, icon: &str, text: &str, block: Option<&str>, is_enabled: bool) -> bool {
    let name = match block {
        Some(block) => format!("{text} : {block}"),
        None => text.to_owned(),
    };
    add(ui, Button::new(icon).small(), text, &name, is_enabled)
}

/// Sans cadre tant que la souris n'est pas dessus, pour un bouton secondaire.
pub fn discreet(ui: &mut Ui, icon: &str, text: &str) -> bool {
    let button = Button::new(icon).small().frame_when_inactive(false);
    ui.scope(|ui| {
        // L'icône seule est visible : c'est elle qui s'aligne sur ce qui l'entoure.
        ui.spacing_mut().button_padding.x = DISCREET_PADDING;
        add(ui, button, text, text, true)
    })
    .inner
}

fn add(ui: &mut Ui, button: Button<'_>, text: &str, name: &str, is_enabled: bool) -> bool {
    let response = ui.add_enabled(is_enabled, button);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, is_enabled, name));
    response.on_hover_text(text).clicked()
}
