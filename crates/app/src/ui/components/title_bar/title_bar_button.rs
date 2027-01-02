//! Un bouton de la barre de titre : un onglet, l'accueil, les réglages ou un bouton de la fenêtre.

use eframe::egui::{
    Align2, CursorIcon, FontId, Pos2, Rect, Response, Sense, Stroke, StrokeKind, TextStyle, Ui,
    WidgetInfo, accesskit::Role, pos2, vec2,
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
const MARK_RADIUS: f32 = 4.5;
const COUNT_SIZE: f32 = 11.0;
const COUNT_HEIGHT: f32 = 15.0;

/// Un repère sur le coin de l'icône. Le nom du bouton dit la même chose en toutes lettres.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    /// RG-322 : un cercle vide, l'outil travaille.
    Working,
    /// RG-322 : un point plein, un résultat n'a pas été vu.
    Unseen,
    /// RG-32 : le nombre de notifications non lues.
    Count(usize),
}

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
    /// Le nom affiché, et la largeur de l'onglet avec lui. Rien si seule l'icône est affichée.
    name: Option<(&'a str, f32)>,
    /// Vide pour les boutons de la fenêtre, qui ne désignent pas une page.
    selected: Option<bool>,
    danger: bool,
    mark: Option<Mark>,
}

impl<'a> TitleBarButton<'a> {
    pub fn new(icon: &'a str, label: &'a str) -> Self {
        Self {
            icon,
            icon_size: ICON_SIZE,
            label,
            name: None,
            selected: None,
            danger: false,
            mark: None,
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

    pub fn with_name(self, name: &'a str, width: f32) -> Self {
        Self {
            name: Some((name, width)),
            ..self
        }
    }

    pub fn marked(self, mark: Option<Mark>) -> Self {
        Self { mark, ..self }
    }

    pub fn danger(self) -> Self {
        Self {
            danger: true,
            ..self
        }
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let width = self.name.map_or(BUTTON_WIDTH, |(_, width)| width);
        let size = vec2(width, HEIGHT);
        // Capte aussi le glissement : sinon, bouger un peu en cliquant déplacerait la fenêtre.
        let (rect, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
        let response = response.on_hover_cursor(CursorIcon::PointingHand);
        response.widget_info(|| match self.selected {
            Some(selected) => WidgetInfo::selected(Role::Button, true, selected, self.label),
            None => WidgetInfo::labeled(Role::Button, true, self.label),
        });
        self.paint(ui, rect, &response);
        if self.name.is_some() && self.mark.is_none() {
            response
        } else {
            // RG-63 : sans nom affiché, il apparaît au survol. RG-322 : le sens du repère aussi.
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
        let mut icon_at = rect.center();
        if let Some((name, _)) = self.name {
            icon_at.x = rect.left() + TAB_PADDING + ICON_SIZE / 2.0;
            let name_at = Pos2::new(icon_at.x + ICON_SIZE / 2.0 + TAB_GAP, icon_at.y);
            let name_font = TextStyle::Button.resolve(ui.style());
            painter.text(icon_at, Align2::CENTER_CENTER, self.icon, icon_font, color);
            painter.text(name_at, Align2::LEFT_CENTER, name, name_font, color);
        } else {
            painter.text(icon_at, Align2::CENTER_CENTER, self.icon, icon_font, color);
        }
        if let Some(mark) = self.mark {
            paint_mark(ui, mark, icon_at + vec2(ICON_SIZE, -ICON_SIZE) / 2.0);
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

fn paint_mark(ui: &Ui, mark: Mark, center: Pos2) {
    let (painter, visuals) = (ui.painter(), ui.visuals());
    let accent = visuals.selection.bg_fill;
    match mark {
        // Le fond cache le trait de l'icône : le cercle reste lisible.
        Mark::Working => {
            let outline = Stroke::new(1.5, accent);
            painter.circle(center, MARK_RADIUS, visuals.window_fill, outline);
        }
        Mark::Unseen => {
            painter.circle_filled(center, MARK_RADIUS, accent);
        }
        Mark::Count(count) => {
            let font = FontId::proportional(COUNT_SIZE);
            let color = visuals.selection.stroke.color;
            let text = painter.layout_no_wrap(count.to_string(), font, color);
            let width = (text.size().x + COUNT_HEIGHT / 2.0).max(COUNT_HEIGHT);
            let pill = Rect::from_center_size(center, vec2(width, COUNT_HEIGHT));
            painter.rect_filled(pill, COUNT_HEIGHT / 2.0, accent);
            painter.galley(center - text.size() / 2.0, text, color);
        }
    }
}
