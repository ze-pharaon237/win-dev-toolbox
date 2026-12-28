//! Une page dans le panneau : son nom, son algorithme, son état et son épingle (RG-116, RG-117).

use eframe::egui::{
    Button, Key, Rect, RichText, Sense, StrokeKind, TextEdit, TextStyle, TextWrapMode, Ui, Vec2,
    WidgetInfo, WidgetText, accesskit::Role, vec2,
};
use egui_phosphor::regular as icons;

use super::pages_panel::PageAction;
use crate::tools::jwt::{
    domain::page_list::{Entry, PageId},
    texts::Texts,
};

const PADDING: Vec2 = vec2(10.0, 6.0);
const LINE_GAP: f32 = 2.0;
/// Entre l'épingle et le nom.
const PIN_GAP: f32 = 4.0;
const RADIUS: u8 = 6;
/// Le trait à gauche de la page affichée.
const MARK_WIDTH: f32 = 3.0;
const MAX_NAME: usize = 60;

/// Un nom en cours de saisie.
pub struct Renaming {
    pub id: PageId,
    name: String,
    /// Le champ a reçu le clavier.
    has_started: bool,
}

impl Renaming {
    pub fn new(id: PageId, name: String) -> Self {
        Self {
            id,
            name,
            has_started: false,
        }
    }
}

pub fn show(
    ui: &mut Ui,
    entry: &Entry,
    is_current: bool,
    can_pin: bool,
    texts: &Texts,
    now: i64,
    actions: &mut Vec<PageAction>,
) {
    let details = texts.page_details(&entry.summary, now);
    let label = format!("{} : {details}", entry.name);

    let width = ui.available_width();
    let room = width - 2.0 * PADDING.x;
    let galley = |text: RichText, style: TextStyle, room: f32| {
        let text = WidgetText::from(text);
        text.into_galley(ui, Some(TextWrapMode::Truncate), room, style)
    };
    // RG-167 : l'épingle est à la couleur du thème.
    let pin = entry.is_pinned.then(|| {
        let icon = RichText::new(icons::PUSH_PIN).color(ui.visuals().selection.bg_fill);
        galley(icon, TextStyle::Body, room)
    });
    let pin_width = pin.as_ref().map_or(0.0, |pin| pin.size().x + PIN_GAP);
    let name = galley(
        RichText::new(&entry.name),
        TextStyle::Body,
        room - pin_width,
    );
    let details = galley(RichText::new(details).weak(), TextStyle::Small, room);
    let height = name.size().y + LINE_GAP + details.size().y + 2.0 * PADDING.y;

    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, is_current, &label));
    let visuals = ui.visuals();
    let painter = ui.painter();
    if is_current || response.hovered() || response.has_focus() {
        painter.rect_filled(rect, RADIUS, visuals.faint_bg_color);
    }
    if response.has_focus() {
        let stroke = visuals.widgets.active.bg_stroke;
        painter.rect_stroke(rect, RADIUS, stroke, StrokeKind::Inside);
    }
    if is_current {
        let mark = Rect::from_min_size(rect.min, vec2(MARK_WIDTH, rect.height()));
        painter.rect_filled(mark, RADIUS, visuals.selection.bg_fill);
    }
    let at = rect.min + PADDING;
    let second = at + vec2(0.0, name.size().y + LINE_GAP);
    if let Some(pin) = pin {
        painter.galley(at, pin, visuals.selection.bg_fill);
    }
    painter.galley(at + vec2(pin_width, 0.0), name, visuals.text_color());
    painter.galley(second, details, visuals.weak_text_color());

    // RG-169 : le premier clic a déjà ouvert la page.
    if response.double_clicked() {
        actions.push(PageAction::StartRenaming(entry.id));
    } else if response.clicked() && !is_current {
        actions.push(PageAction::Open(entry.id));
    }
    response.context_menu(|ui| {
        let pin = if entry.is_pinned {
            &texts.unpin
        } else {
            &texts.pin
        };
        for (text, is_enabled, action) in [
            (&texts.rename, true, PageAction::StartRenaming(entry.id)),
            (&texts.duplicate_page, true, PageAction::Duplicate(entry.id)),
            (pin, can_pin, PageAction::Pin(entry.id, !entry.is_pinned)),
            (&texts.delete, true, PageAction::Delete(entry.id)),
        ] {
            if ui.add_enabled(is_enabled, Button::new(text)).clicked() {
                actions.push(action);
                ui.close();
            }
        }
    });
}

/// Entrée ou un clic ailleurs valide, Échap abandonne. Un nom vide ne change rien.
pub fn show_renaming(
    ui: &mut Ui,
    renaming: &mut Renaming,
    texts: &Texts,
    actions: &mut Vec<PageAction>,
) {
    let field = TextEdit::singleline(&mut renaming.name)
        .char_limit(MAX_NAME)
        .desired_width(f32::INFINITY)
        .margin(PADDING);
    let response = ui.add(field);
    response.widget_info(|| WidgetInfo::labeled(Role::TextInput, true, &texts.rename));
    if !renaming.has_started {
        renaming.has_started = true;
        response.request_focus();
        return;
    }
    if response.lost_focus() {
        let name = renaming.name.trim();
        let is_abandoned = ui.input(|input| input.key_pressed(Key::Escape));
        actions.push(if is_abandoned || name.is_empty() {
            PageAction::CancelRenaming
        } else {
            PageAction::Rename(renaming.id, name.to_owned())
        });
    }
}
