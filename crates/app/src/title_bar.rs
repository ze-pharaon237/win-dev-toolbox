//! La barre de titre de l'appli, avec un onglet par outil (F-01, ADR 0005).

use eframe::egui::{
    Align2, FontId, Frame, Id, Panel, Pos2, Rect, Response, Sense, Stroke, StrokeKind, TextStyle,
    Ui, Vec2, ViewportCommand, WidgetInfo, accesskit::Role, pos2, vec2,
};
use egui_phosphor::regular as icons;

use crate::{app::View, i18n::Language, tools::Tool, window};

#[cfg(test)]
#[path = "title_bar_test.rs"]
mod title_bar_test;

const HEIGHT: f32 = 44.0;
/// Largeur d'un bouton qui n'affiche qu'une icône, onglet réduit compris.
const BUTTON_WIDTH: f32 = 46.0;
const ICON_SIZE: f32 = 20.0;
const WINDOW_ICON_SIZE: f32 = 15.0;
const TAB_PADDING: f32 = 14.0;
const TAB_GAP: f32 = 8.0;
const UNDERLINE: f32 = 3.0;
/// RG-63 : largeur toujours laissée vide, pour attraper la fenêtre.
const DRAG_WIDTH: f32 = 100.0;
/// À droite : Réglages, puis réduire, agrandir et fermer.
const RIGHT_BUTTONS: f32 = 4.0;

pub fn show(ui: &mut Ui, view: &mut View, tools: &[Box<dyn Tool>], language: Language) {
    let frame = Frame::new().fill(ui.visuals().window_fill);
    Panel::top("title_bar")
        .resizable(false)
        .exact_size(HEIGHT)
        .frame(frame)
        .show(ui, |ui| {
            // En premier : les boutons, ajoutés ensuite, passent devant.
            move_window(ui);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                content(ui, view, tools, language);
            });
        });
}

/// RG-64 : glisser la barre déplace la fenêtre, un double-clic l'agrandit ou la restaure.
fn move_window(ui: &mut Ui) {
    // Sans FOCUSABLE : la touche Tab ne s'arrête pas sur la zone vide.
    let sense = Sense::CLICK | Sense::DRAG;
    let bar = ui.interact(ui.max_rect(), Id::unique("title_bar_drag"), sense);
    if bar.double_clicked() {
        toggle_maximized(ui);
    } else if bar.drag_started() {
        ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
    }
}

fn toggle_maximized(ui: &Ui) {
    let maximized = window::is_maximized(ui);
    ui.ctx()
        .send_viewport_cmd(ViewportCommand::Maximized(!maximized));
}

fn content(ui: &mut Ui, view: &mut View, tools: &[Box<dyn Tool>], language: Language) {
    let texts = &language.texts().bar;

    // RG-27 : retour à l'accueil. Les outils gardent leur contenu.
    let home = Item::new(icons::HOUSE, &texts.home).selected(*view == View::Home);
    if home.show(ui).clicked() {
        *view = View::Home;
    }

    // RG-62 : un onglet fixe par outil. RG-63 : sans assez de place, seul l'onglet affiché
    // garde son nom.
    let right = RIGHT_BUTTONS * BUTTON_WIDTH;
    let names: Vec<f32> = tools
        .iter()
        .map(|tool| named_width(ui, tool.name(language)))
        .collect();
    let all_named = all_names_fit(&names, ui.available_width() - right);
    for (index, tool) in tools.iter().enumerate() {
        let selected = *view == View::Tool(index);
        let mut tab = Item::new(tool.icon(), tool.name(language)).selected(selected);
        if all_named || selected {
            tab = tab.with_name(names[index]);
        }
        if tab.show(ui).clicked() {
            *view = View::Tool(index);
        }
    }

    ui.add_space((ui.available_width() - right).max(0.0));
    let settings = Item::new(icons::GEAR_SIX, &texts.settings).selected(*view == View::Settings);
    if settings.show(ui).clicked() {
        *view = View::Settings;
    }
    window_buttons(ui, language);
}

/// RG-64 : les trois boutons d'une fenêtre Windows.
fn window_buttons(ui: &mut Ui, language: Language) {
    let texts = &language.texts().bar;
    if Item::window(icons::MINUS, &texts.minimize)
        .show(ui)
        .clicked()
    {
        ui.ctx().send_viewport_cmd(ViewportCommand::Minimized(true));
    }
    let (icon, label) = if window::is_maximized(ui) {
        (icons::COPY_SIMPLE, &texts.restore)
    } else {
        (icons::SQUARE, &texts.maximize)
    };
    if Item::window(icon, label).show(ui).clicked() {
        toggle_maximized(ui);
    }
    if Item::window(icons::X, &texts.close)
        .danger()
        .show(ui)
        .clicked()
    {
        ui.ctx().send_viewport_cmd(ViewportCommand::Close);
    }
}

/// Largeur d'un onglet avec son icône et son nom.
fn named_width(ui: &Ui, name: &str) -> f32 {
    let font = TextStyle::Button.resolve(ui.style());
    let color = ui.visuals().text_color();
    let text = ui.painter().layout_no_wrap(name.to_owned(), font, color);
    2.0 * TAB_PADDING + ICON_SIZE + TAB_GAP + text.size().x.ceil()
}

/// RG-63 : vrai si tous les noms tiennent en laissant de quoi attraper la fenêtre.
fn all_names_fit(widths: &[f32], available: f32) -> bool {
    widths.iter().sum::<f32>() + DRAG_WIDTH <= available
}

/// Un bouton de la barre : une icône, avec ou sans nom.
struct Item<'a> {
    icon: &'a str,
    icon_size: f32,
    label: &'a str,
    /// Largeur de l'onglet quand son nom est affiché.
    named_width: Option<f32>,
    /// Vide pour les boutons de la fenêtre, qui ne désignent pas une page.
    selected: Option<bool>,
    danger: bool,
}

impl<'a> Item<'a> {
    fn new(icon: &'a str, label: &'a str) -> Self {
        Self {
            icon,
            icon_size: ICON_SIZE,
            label,
            named_width: None,
            selected: None,
            danger: false,
        }
    }

    fn window(icon: &'a str, label: &'a str) -> Self {
        Self {
            icon_size: WINDOW_ICON_SIZE,
            ..Self::new(icon, label)
        }
    }

    fn selected(self, selected: bool) -> Self {
        Self {
            selected: Some(selected),
            ..self
        }
    }

    fn with_name(self, width: f32) -> Self {
        Self {
            named_width: Some(width),
            ..self
        }
    }

    fn danger(self) -> Self {
        Self {
            danger: true,
            ..self
        }
    }

    fn show(self, ui: &mut Ui) -> Response {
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
