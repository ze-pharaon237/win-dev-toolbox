//! Le menu d'un bouton de la barre, à la souris et au clavier (RG-387, RG-389, RG-449).

use eframe::egui::{
    Button, Event, Id, Key, Popup, Response, ScrollArea, Stroke, StrokeKind, Ui, WidgetInfo,
    accesskit::Role, text::LayoutJob,
};

use crate::ui::components::first_letter;

/// La part de la fenêtre qu'un menu peut couvrir.
const LONGEST_SHARE: f32 = 0.6;

pub struct Item<'a> {
    pub name: &'a str,
    pub text: LayoutJob,
    /// Le choix actuel.
    pub is_current: bool,
}

/// `button` ouvre ce menu. `is_asked` : son raccourci vient d'être pressé. Rend le numéro de l'élément
/// choisi.
pub fn show(ui: &Ui, button: &Response, is_asked: bool, items: Vec<Item<'_>>) -> Option<usize> {
    let menu = Popup::menu(button);
    let id = menu.get_id();
    if is_asked {
        Popup::toggle_id(ui.ctx(), id);
    }
    // Vide quand le menu est fermé.
    let marked_id = Id::unique(("bar_menu", id));
    let is_open = menu.is_open();
    let current = items.iter().position(|item| item.is_current);
    let known = ui.data(|data| data.get_temp::<usize>(marked_id));
    let mut marked = known.or(current).unwrap_or_default();
    let mut chosen = None;
    // Le clic ou le raccourci qui l'ouvre n'y choisit rien.
    if is_open && known.is_some() {
        for key in take_keys(ui) {
            match key {
                Key::ArrowDown => marked = (marked + 1) % items.len(),
                Key::ArrowUp => marked = (marked + items.len() - 1) % items.len(),
                Key::Home => marked = 0,
                Key::End => marked = items.len() - 1,
                Key::Enter => chosen = Some(marked),
                Key::Escape => Popup::close_id(ui.ctx(), id),
                _ => {
                    let names = items.iter().map(|item| item.name);
                    marked = first_letter::next(names, Some(marked), key).unwrap_or(marked);
                }
            }
        }
    }
    let has_moved = known != Some(marked);
    let room = ui.ctx().content_rect().height() * LONGEST_SHARE;
    menu.show(|ui| {
        // Une longue liste défile, et suit le clavier.
        let list = ScrollArea::vertical()
            .max_height(room)
            .min_scrolled_height(room);
        list.show(ui, |ui| {
            for (at, item) in items.into_iter().enumerate() {
                let mut button = Button::new(item.text);
                if at == marked {
                    button = button.fill(ui.visuals().faint_bg_color);
                }
                let response = ui.add(button);
                if at == marked {
                    // Par-dessus : le contour d'un bouton prend de la place, et couperait un nom long.
                    let visuals = ui.visuals();
                    let edge = Stroke::new(1.0, visuals.selection.bg_fill);
                    let radius = visuals.widgets.inactive.corner_radius;
                    let painter = ui.painter();
                    painter.rect_stroke(response.rect, radius, edge, StrokeKind::Inside);
                }
                if at == marked && has_moved {
                    response.scroll_to_me(None);
                }
                response.widget_info(|| {
                    WidgetInfo::selected(Role::MenuItem, true, item.is_current, item.name)
                });
                if response.clicked() {
                    chosen = Some(at);
                }
            }
        });
    });
    if chosen.is_some() {
        Popup::close_id(ui.ctx(), id);
    }
    if Popup::is_id_open(ui.ctx(), id) {
        ui.data_mut(|data| data.insert_temp(marked_id, marked));
    } else {
        ui.data_mut(|data| data.remove_temp::<usize>(marked_id));
    }
    chosen
}

/// RG-389 : tant qu'un menu est ouvert, rien de ce que je tape n'arrive à la note. Rend les touches
/// pressées, quelle que soit la touche tenue avec elles.
pub fn take_keys(ui: &Ui) -> Vec<Key> {
    let mut keys = Vec::new();
    ui.input_mut(|input| {
        input.events.retain(|event| match event {
            Event::Key { key, pressed, .. } => {
                keys.extend(pressed.then_some(*key));
                false
            }
            Event::Text(_) | Event::Paste(_) | Event::Copy | Event::Cut | Event::Ime(_) => false,
            _ => true,
        });
    });
    keys
}
