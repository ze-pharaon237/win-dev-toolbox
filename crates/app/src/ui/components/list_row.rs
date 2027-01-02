//! Une ligne d'un panneau : un nom, un détail dessous, et une épingle (RG-116, RG-167, RG-350).
//! Le menu des Réglages s'en sert aussi, sans détail ni épingle (RG-493).

use eframe::egui::{
    CursorIcon, Rect, Response, RichText, Sense, StrokeKind, TextStyle, TextWrapMode, Ui, Vec2,
    WidgetInfo, WidgetText, accesskit::Role, vec2,
};
use egui_phosphor::regular as icons;

pub const PADDING: Vec2 = vec2(10.0, 6.0);
const LINE_GAP: f32 = 2.0;
/// Entre l'épingle et le nom.
const PIN_GAP: f32 = 4.0;
const RADIUS: u8 = 6;
/// Le trait à gauche de la ligne affichée.
const MARK_WIDTH: f32 = 3.0;

pub struct ListRow<'a> {
    pub name: &'a str,
    /// Vide : la ligne ne montre que le nom.
    pub details: &'a str,
    /// C'est ce qui est affiché à côté du panneau.
    pub is_current: bool,
    pub is_pinned: bool,
    /// Dessinée devant le nom, comme un cadenas. Un lecteur d'écran ne la lit pas : `details` le dit.
    pub icon: Option<&'a str>,
}

impl ListRow<'_> {
    pub fn show(self, ui: &mut Ui) -> Response {
        let has_details = !self.details.is_empty();
        let label = if has_details {
            format!("{} : {}", self.name, self.details)
        } else {
            self.name.to_owned()
        };
        let width = ui.available_width();
        let room = width - 2.0 * PADDING.x;
        let galley = |text: RichText, style: TextStyle, room: f32| {
            let text = WidgetText::from(text);
            text.into_galley(ui, Some(TextWrapMode::Truncate), room, style)
        };
        // RG-167 : l'épingle est à la couleur du thème.
        let pin = self.is_pinned.then(|| {
            let icon = RichText::new(icons::PUSH_PIN).color(ui.visuals().selection.bg_fill);
            galley(icon, TextStyle::Body, room)
        });
        let pin_width = pin.as_ref().map_or(0.0, |pin| pin.size().x + PIN_GAP);
        let name = match self.icon {
            Some(icon) => RichText::new(format!("{icon} {}", self.name)),
            None => RichText::new(self.name),
        };
        let name = galley(name, TextStyle::Body, room - pin_width);
        let details = has_details.then(|| {
            let details = RichText::new(self.details).weak();
            galley(details, TextStyle::Small, room)
        });
        let details_height = details
            .as_ref()
            .map_or(0.0, |text| LINE_GAP + text.size().y);
        let height = name.size().y + details_height + 2.0 * PADDING.y;

        let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
        let response = response.on_hover_cursor(CursorIcon::PointingHand);
        response.widget_info(|| WidgetInfo::selected(Role::Button, true, self.is_current, &label));
        let visuals = ui.visuals();
        let painter = ui.painter();
        if self.is_current || response.hovered() || response.has_focus() {
            painter.rect_filled(rect, RADIUS, visuals.faint_bg_color);
        }
        if response.has_focus() {
            let stroke = visuals.widgets.active.bg_stroke;
            painter.rect_stroke(rect, RADIUS, stroke, StrokeKind::Inside);
        }
        if self.is_current {
            let mark = Rect::from_min_size(rect.min, vec2(MARK_WIDTH, rect.height()));
            painter.rect_filled(mark, RADIUS, visuals.selection.bg_fill);
        }
        let at = rect.min + PADDING;
        let second = at + vec2(0.0, name.size().y + LINE_GAP);
        if let Some(pin) = pin {
            painter.galley(at, pin, visuals.selection.bg_fill);
        }
        painter.galley(at + vec2(pin_width, 0.0), name, visuals.text_color());
        if let Some(details) = details {
            painter.galley(second, details, visuals.weak_text_color());
        }
        response
    }
}
