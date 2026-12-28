//! Un bouton de la barre de titre : un onglet, l'accueil, les réglages ou un bouton de la fenêtre.

use eframe::egui::{
    Align2, FontId, Pos2, Rect, Response, Sense, Stroke, StrokeKind, TextStyle, Ui, WidgetInfo,
    accesskit::Role, pos2, vec2,
};

/// Hauteur de la barre de titre.
pub const HEIGHT: f32 = 44.0;
/// Largeur d'un bouton qui n'affiche qu'une icône, onglet réduit compris.
pub const BUTTON_WIDTH: f32 = 46.0;
const ICON_SIZE: f32 = 20.0;
const WINDOW_ICON_SIZE: f32 = 15.0;
const TAB_PADDING: f32 = 14.0;
const TAB_GAP: f32 = 8.0;
const UNDERLINE: f32 = 3.0;

/// Largeur d'un onglet avec son icône et son nom.
pub fn named_width(ui: &Ui, name: &str) -> f32 {
    let font = TextStyle::Button.resolve(ui.style());
    let color = ui.visuals().text_color();
    let text = ui.painter().layout_no_wrap(name.to_owned(), font, color);
    2.0 * TAB_PADDING + ICON_SIZE + TAB_GAP + text.size().x.ceil()
}

/// Un bouton de la barre : une icône, avec ou sans nom.
pub struct TitleBarButton<'a> {
    icon: &'a str,
    icon_size: f32,
    label: &'a str,
    /// Largeur de l'onglet quand son nom est affiché.
    named_width: Option<f32>,
    /// Vide pour les boutons de la fenêtre, qui ne désignent pas une page.
    selected: Option<bool>,
    danger: bool,
}

impl<'a> TitleBarButton<'a> {
    pub fn new(icon: &'a str, label: &'a str) -> Self {
        Self {
            icon,
            icon_size: ICON_SIZE,
            label,
            named_width: None,
            selected: None,
            danger: false,
        }
    }

    pub fn window(icon: &'a str, label: &'a str) -> Self {
        Self {
            icon_size: WINDOW_ICON_SIZE,
            ..Self::new(icon, label)
        }
    }

    pub fn selected(self, selected: bool) -> Self {
        Self {
            selected: Some(selected),
            ..self
        }
    }

    pub fn with_name(self, width: f32) -> Self {
        Self {
            named_width: Some(width),
            ..self
        }
    }

    pub fn danger(self) -> Self {
        Self {
            danger: true,
            ..self
        }
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let size = vec2(self.named_width.unwrap_or(BUTTON_WIDTH), HEIGHT);
        // Capte aussi le glissement : sinon, bouger un peu en cliquant déplacerait la fenêtre.
        let (rect, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
        response.widget_info(|| match self.selected {
            Some(selected) => WidgetInfo::selected(Role::Button, true, selected, self.label),
            None => WidgetInfo::labeled(Role::Button, true, self.label),
        });
        self.paint(ui, rect, &response);
        if self.named_width.is_some() {
            response
        } else {
            // RG-63 : sans nom affiché, il apparaît au survol.
            response.on_hover_text(self.label)
        }
    }

    fn paint(&self, ui: &Ui, rect: Rect, response: &Response) {
        let visuals = ui.visuals();
        let painter = ui.painter();
        let selected = self.selected == Some(true);

        let mut color = visuals.text_color();
        if self.danger && response.hovered() {
            painter.rect_filled(rect, 0.0, visuals.error_fg_color);
            color = visuals.panel_fill;
        } else if selected || response.hovered() {
            painter.rect_filled(rect, 0.0, visuals.faint_bg_color);
        }

        let icon_font = FontId::proportional(self.icon_size);
        if self.named_width.is_some() {
            let icon_at = pos2(rect.left() + TAB_PADDING + ICON_SIZE / 2.0, rect.center().y);
            let name_at = Pos2::new(icon_at.x + ICON_SIZE / 2.0 + TAB_GAP, icon_at.y);
            let name_font = TextStyle::Button.resolve(ui.style());
            painter.text(icon_at, Align2::CENTER_CENTER, self.icon, icon_font, color);
            painter.text(name_at, Align2::LEFT_CENTER, self.label, name_font, color);
        } else {
            let center = rect.center();
            painter.text(center, Align2::CENTER_CENTER, self.icon, icon_font, color);
        }

        let accent = visuals.selection.bg_fill;
        if selected {
            // RG-02 : un trait sous l'onglet affiché, pas seulement une couleur.
            let underline = Rect::from_min_max(
                pos2(rect.left(), rect.bottom() - UNDERLINE),
                rect.right_bottom(),
            );
            painter.rect_filled(underline, 0.0, accent);
        }
        if response.has_focus() {
            let outline = Stroke::new(2.0, accent);
            painter.rect_stroke(rect, 0.0, outline, StrokeKind::Inside);
        }
    }
}
