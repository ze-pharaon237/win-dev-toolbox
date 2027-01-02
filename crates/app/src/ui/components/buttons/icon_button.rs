//! Un bouton qui n'affiche qu'une icône (RG-151, RG-712).

use eframe::egui::{Button, RichText, Ui, WidgetInfo, accesskit::Role, vec2};

use crate::ui::style;

const DISCREET_PADDING: f32 = 4.0;
const ICON_SIZE: f32 = 17.0;
pub const HEIGHT: f32 = 26.0;

/// RG-713, RG-714 : la couleur de l'icône, seulement si elle a un sens.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Look {
    /// Grise, et de la couleur du texte sous la souris.
    Plain,
    /// Une action de la barre du haut : de la couleur du texte.
    Bright,
    /// Ce qui efface : rouge.
    Removal,
    /// Ce qui supprime une ligne d'une liste : rouge seulement sous la souris.
    ListRemoval,
    /// Un cadenas fermé : plein, de la couleur des avertissements.
    Locked,
}

/// Une icône, et son nom au survol. Le bloc distingue deux boutons du même nom pour un
/// lecteur d'écran.
pub fn show(ui: &mut Ui, icon: &str, text: &str, block: Option<&str>, is_enabled: bool) -> bool {
    styled(ui, icon, text, block, is_enabled, Look::Plain)
}

pub fn styled(
    ui: &mut Ui,
    icon: &str,
    text: &str,
    block: Option<&str>,
    is_enabled: bool,
    look: Look,
) -> bool {
    let name = match block {
        Some(block) => format!("{text} : {block}"),
        None => text.to_owned(),
    };
    add(ui, icon, text, &name, is_enabled, look)
}

/// Le même aspect, pour un bouton qui ouvre un menu.
pub fn plain(ui: &Ui, icon: &str) -> Button<'static> {
    let icon = RichText::new(icon).size(ICON_SIZE);
    Button::new(icon.color(ui.visuals().weak_text_color()))
        .small()
        .min_size(vec2(0.0, HEIGHT))
        .frame_when_inactive(false)
}

/// Plus étroit, pour un bouton secondaire.
pub fn discreet(ui: &mut Ui, icon: &str, text: &str) -> bool {
    ui.scope(|ui| {
        // L'icône seule est visible : c'est elle qui s'aligne sur ce qui l'entoure.
        ui.spacing_mut().button_padding.x = DISCREET_PADDING;
        add(ui, icon, text, text, true, Look::Plain)
    })
    .inner
}

fn add(ui: &mut Ui, icon: &str, text: &str, name: &str, is_enabled: bool, look: Look) -> bool {
    let response = ui.scope(|ui| {
        let visuals = ui.visuals_mut();
        let (weak, normal) = (visuals.weak_text_color(), visuals.text_color());
        let (warning, error) = (visuals.warn_fg_color, visuals.error_fg_color);
        let (rest, lit) = match look {
            Look::Plain => (weak, normal),
            Look::Bright => (normal, normal),
            Look::Removal => (error, error),
            Look::ListRemoval => (weak, error),
            Look::Locked => (warning, warning),
        };
        let widgets = &mut visuals.widgets;
        widgets.inactive.fg_stroke.color = rest;
        widgets.hovered.fg_stroke.color = lit;
        widgets.active.fg_stroke.color = lit;
        let mut icon = RichText::new(icon).size(ICON_SIZE);
        if look == Look::Locked {
            icon = icon.family(style::filled_icons());
        }
        let button = Button::new(icon)
            .small()
            .min_size(vec2(0.0, HEIGHT))
            .frame_when_inactive(false);
        ui.add_enabled(is_enabled, button)
    });
    let response = response.inner;
    response.widget_info(|| WidgetInfo::labeled(Role::Button, is_enabled, name));
    response.on_hover_text(text).clicked()
}
