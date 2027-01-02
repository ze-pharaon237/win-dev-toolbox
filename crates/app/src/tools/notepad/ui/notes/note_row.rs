//! Une note dans la liste. Celle qui est affichée touche la page, comme un onglet (RG-575, RG-576).

use eframe::egui::{
    Align2, CornerRadius, CursorIcon, FontId, Id, Rect, Response, RichText, Sense, Stroke,
    StrokeKind, TextStyle, TextWrapMode, Ui, Vec2, WidgetInfo, WidgetText, accesskit::Role, pos2,
    vec2,
};
use egui_phosphor::regular as icons;

use crate::{tools::notepad::ui::color_icons, ui::style};

pub const PADDING: Vec2 = vec2(14.0, 6.0);
const LINE_GAP: f32 = 2.0;
const PIN_GAP: f32 = 4.0;
pub const RADIUS: u8 = 6;
/// Un peu plus petit que le texte de l'appli : la liste reste légère.
const NAME_SIZE: f32 = 14.0;
const DETAILS_SIZE: f32 = 11.5;
const PIN_SIZE: f32 = 13.0;
/// Vers le fond, pour ce qui se lit en dernier.
const FADING: f32 = 0.2;
const MARK_WIDTH: f32 = 3.0;
/// La zone de la croix, et son dessin.
const CROSS: f32 = 28.0;
const CROSS_SIZE: f32 = 13.0;

pub struct NoteRow<'a> {
    /// Toujours le même pour cette note. Celui qu'egui donne dépend du rang : il changerait pendant que je la
    /// tire, et la souris la lâcherait.
    pub id: Id,
    pub name: &'a str,
    pub details: &'a str,
    pub is_current: bool,
    pub is_pinned: bool,
    /// Dans « Ouvertes » : elle a une croix, et touche la page si elle est affichée.
    pub is_open: bool,
    /// RG-522 : un cadenas.
    pub icon: Option<&'a str>,
    /// Le nom de la croix.
    pub close: String,
    /// Le bord gauche de la page.
    pub page: f32,
}

pub struct RowResponse {
    pub row: Response,
    pub is_closed: bool,
    /// La place à l'écran de la note affichée.
    pub place: Rect,
}

impl NoteRow<'_> {
    pub fn show(self, ui: &mut Ui) -> RowResponse {
        let width = ui.available_width();
        let cross_width = if self.is_open { CROSS } else { 0.0 };
        let room = width - PADDING.x - cross_width.max(4.0);
        let accent = ui.visuals().selection.bg_fill;
        let galley = |text: RichText, style: TextStyle, room: f32| {
            let text = WidgetText::from(text);
            text.into_galley(ui, Some(TextWrapMode::Truncate), room, style)
        };
        let pin = self.is_pinned.then(|| {
            // Dans « Toutes », une épingle pâle : rien n'y attire l'œil.
            let icon = if self.is_open {
                color_icons::PIN
            } else {
                icons::PUSH_PIN
            };
            let icon = RichText::new(icon).size(PIN_SIZE);
            galley(icon, TextStyle::Body, room)
        });
        let pin_width = pin.as_ref().map_or(0.0, |pin| pin.size().x + PIN_GAP);
        let mut name = match self.icon {
            Some(icon) => RichText::new(format!("{icon} {}", self.name)),
            None => RichText::new(self.name),
        };
        name = name.size(NAME_SIZE);
        if self.is_current {
            name = name.family(style::bold());
        }
        let name = galley(name, TextStyle::Body, room - pin_width);
        let details = galley(
            RichText::new(self.details).size(DETAILS_SIZE),
            TextStyle::Small,
            room,
        );
        let height = name.size().y + LINE_GAP + details.size().y + 2.0 * PADDING.y;

        let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
        let mut row = ui.interact(rect, self.id, Sense::click_and_drag());
        // Déplacée, elle a le curseur du glissement.
        if !row.dragged() {
            row = row.on_hover_cursor(CursorIcon::PointingHand);
        }
        let label = format!("{} : {}", self.name, self.details);
        row.widget_info(|| WidgetInfo::selected(Role::Button, true, self.is_current, &label));
        let zone = Rect::from_min_max(pos2(rect.right() - CROSS, rect.top()), rect.max);
        let cross = self.is_open.then(|| {
            let cross = ui.interact(zone, row.id.with("close"), Sense::click());
            let cross = cross.on_hover_cursor(CursorIcon::PointingHand);
            cross.widget_info(|| WidgetInfo::labeled(Role::Button, true, &self.close));
            cross
        });
        let is_over = cross.as_ref().is_some_and(Response::hovered);

        let visuals = ui.visuals();
        let clip = ui.clip_rect().with_max_x(self.page + 1.0);
        let wide = ui.painter().with_clip_rect(clip);
        if self.is_current && self.is_open {
            // Le bord droit est sous la page : il n'est pas dessiné.
            let radius = CornerRadius {
                nw: RADIUS,
                sw: RADIUS,
                ..CornerRadius::ZERO
            };
            let whole = rect.with_max_x(self.page + 10.0);
            let edge = visuals.widgets.noninteractive.bg_stroke;
            wide.rect(whole, radius, visuals.window_fill, edge, StrokeKind::Inside);
            let mark = Rect::from_min_size(rect.min, vec2(MARK_WIDTH, rect.height()));
            wide.rect_filled(mark, radius, accent);
        } else if self.is_current || row.hovered() || row.dragged() || is_over {
            ui.painter()
                .rect_filled(rect, RADIUS, visuals.faint_bg_color);
        }
        let painter = ui.painter();
        if row.has_focus() {
            let edge = Stroke::new(1.5, accent);
            painter.rect_stroke(rect, RADIUS, edge, StrokeKind::Inside);
        }
        let weak = visuals.weak_text_color();
        let faded = weak.lerp_to_gamma(visuals.panel_fill, FADING);
        let color = if self.is_open || self.is_current {
            visuals.text_color()
        } else {
            visuals.weak_text_color()
        };
        let at = rect.min + PADDING;
        let second = at + vec2(0.0, name.size().y + LINE_GAP);
        if let Some(pin) = pin {
            painter.galley(at, pin, if self.is_open { accent } else { faded });
        }
        painter.galley(at + vec2(pin_width, 0.0), name, color);
        painter.galley(second, details, faded);
        if self.is_open {
            let color = if is_over {
                visuals.strong_text_color()
            } else {
                visuals.weak_text_color()
            };
            let font = FontId::proportional(CROSS_SIZE);
            painter.text(zone.center(), Align2::CENTER_CENTER, icons::X, font, color);
        }
        let is_closed = cross.is_some_and(|cross| cross.on_hover_text(&self.close).clicked());
        RowResponse {
            place: rect.intersect(ui.clip_rect()),
            row,
            is_closed,
        }
    }
}
