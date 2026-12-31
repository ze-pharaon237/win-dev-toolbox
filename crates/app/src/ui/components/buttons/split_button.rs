//! Un bouton avec un menu (RG-588) : un seul bouton à l'écran, et deux zones, son action puis la flèche.

use eframe::egui::{
    Align2, Button, CornerRadius, FontId, Popup, Response, Stroke, StrokeKind, Ui, Vec2,
    WidgetText, vec2,
};
use egui_phosphor::regular as icons;

const ARROW_ICON: f32 = 14.0;
/// Un peu plus de place à droite de la flèche qu'à sa gauche.
const ARROW_SHIFT: f32 = 2.5;
const ARROW_PADDING: f32 = 2.0;

pub struct SplitButton {
    pub text: WidgetText,
    pub is_on: bool,
    /// Avec un fond et un cadre, comme les autres choix d'une page. Sinon, seulement sous la souris.
    pub is_framed: bool,
    /// L'action, puis la flèche.
    pub are_enabled: [bool; 2],
    pub least: Vec2,
    pub arrow_width: f32,
    /// De chaque côté du texte.
    pub padding: f32,
}

impl SplitButton {
    /// Rend les deux zones. Le menu s'ouvre sous la seconde, avec `Popup::menu`.
    pub fn show(self, ui: &mut Ui) -> [Response; 2] {
        let visuals = ui.visuals();
        let accent = visuals.selection.bg_fill;
        let is_filled = self.is_framed && self.is_on;
        let lit = match is_filled {
            true => accent,
            false => visuals.widgets.hovered.weak_bg_fill,
        };
        let rest = visuals.widgets.inactive.bg_stroke;
        let whole = visuals.widgets.inactive.corner_radius;
        let left = CornerRadius {
            ne: 0,
            se: 0,
            ..whole
        };
        let right = CornerRadius {
            nw: 0,
            sw: 0,
            ..whole
        };
        let caret = if !self.are_enabled[1] {
            visuals.weak_text_color().gamma_multiply(0.5)
        } else if is_filled {
            visuals.selection.stroke.color
        } else {
            visuals.text_color()
        };
        // La bordure est dessinée après, autour des deux zones. egui la compte dans la largeur d'un
        // bouton : une zone qui en aurait une seulement sous la souris changerait de largeur.
        let looks = visuals.widgets.clone();
        let faint = visuals.faint_bg_color;
        let widgets = &mut ui.visuals_mut().widgets;
        for look in [
            &mut widgets.inactive,
            &mut widgets.hovered,
            &mut widgets.active,
            &mut widgets.open,
        ] {
            look.bg_stroke = Stroke::NONE;
            if is_filled {
                look.weak_bg_fill = accent;
            }
        }
        if self.is_on && !self.is_framed {
            widgets.inactive.weak_bg_fill = faint;
        }
        let (gap, padding) = (ui.spacing().item_spacing.x, ui.spacing().button_padding.x);
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.spacing_mut().button_padding.x = self.padding;
        let main = Button::new(self.text)
            .corner_radius(left)
            .min_size(self.least);
        let main = ui.add_enabled(self.are_enabled[0], main);
        ui.spacing_mut().item_spacing.x = gap;
        ui.spacing_mut().button_padding.x = ARROW_PADDING;
        let arrow = Button::new(WidgetText::default())
            .corner_radius(right)
            .min_size(vec2(self.arrow_width, self.least.y));
        let arrow = ui.add_enabled(self.are_enabled[1], arrow);
        ui.spacing_mut().button_padding.x = padding;
        ui.visuals_mut().widgets = looks;

        // Une seule bordure pour les deux zones, et seule celle sous la souris est éclairée.
        let is_open = Popup::menu(&arrow).is_open();
        if is_open {
            // La flèche reste éclairée tant que son menu est ouvert.
            ui.painter().rect_filled(arrow.rect, right, lit);
        }
        let edge = if self.is_on {
            Stroke::new(1.5, accent)
        } else if is_open || main.hovered() || arrow.hovered() {
            hover_edge(ui)
        } else if self.is_framed {
            rest
        } else {
            Stroke::NONE
        };
        let font = FontId::proportional(ARROW_ICON);
        let at = arrow.rect.center() - vec2(ARROW_SHIFT, 0.0);
        ui.painter()
            .text(at, Align2::CENTER_CENTER, icons::CARET_DOWN, font, caret);
        let both = main.rect.union(arrow.rect);
        ui.painter()
            .rect_stroke(both, whole, edge, StrokeKind::Inside);
        [main, arrow]
    }
}

/// La bordure d'un bouton sous la souris.
pub fn hover_edge(ui: &Ui) -> Stroke {
    Stroke::new(1.0, ui.visuals().weak_text_color().gamma_multiply(0.6))
}
