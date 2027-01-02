//! Des onglets sous un titre : un seul est affiché, et un trait marque son nom (RG-705, RG-711).

use eframe::egui::{
    CursorIcon, EventFilter, Key, Rect, Response, Sense, StrokeKind, TextStyle, Ui, WidgetInfo,
    accesskit::Role, pos2, vec2,
};

#[cfg(test)]
#[path = "tab_bar_test.rs"]
mod tab_bar_test;

/// De chaque côté d'un nom.
const PADDING: f32 = 12.0;
const MARK_HEIGHT: f32 = 2.0;
const RADIUS: u8 = 5;

/// Rend la place de l'onglet choisi, s'il change.
pub fn show(ui: &mut Ui, names: &[&str], current: usize) -> Option<usize> {
    let bar = ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        let tabs = names.iter().enumerate();
        let tabs = tabs.map(|(index, name)| show_tab(ui, name, index == current));
        tabs.collect::<Vec<Response>>()
    });
    let (tabs, place) = (bar.inner, bar.response.rect);
    let line = ui.visuals().window_stroke;
    ui.painter()
        .hline(ui.max_rect().x_range(), place.bottom(), line);

    let clicked = tabs.iter().position(Response::clicked);
    let moved = tabs.get(current).and_then(|tab| follow_arrows(ui, tab));
    let moved = moved.and_then(|step| current.checked_add_signed(step));
    if let Some(next) = moved.and_then(|index| tabs.get(index)) {
        next.request_focus();
    }
    let chosen = clicked.or(moved);
    chosen.filter(|index| *index != current && *index < names.len())
}

/// RG-711 : `←` et `→`, quand l'onglet affiché a le clavier.
fn follow_arrows(ui: &Ui, tab: &Response) -> Option<isize> {
    if !tab.has_focus() {
        return None;
    }
    // Sans ce filtre, egui se sert des flèches pour passer à un autre élément de la page.
    let filter = EventFilter {
        horizontal_arrows: true,
        ..EventFilter::default()
    };
    ui.memory_mut(|memory| memory.set_focus_lock_filter(tab.id, filter));
    ui.input(|input| {
        if input.key_pressed(Key::ArrowLeft) {
            Some(-1)
        } else {
            input.key_pressed(Key::ArrowRight).then_some(1)
        }
    })
}

fn show_tab(ui: &mut Ui, name: &str, is_current: bool) -> Response {
    let font = TextStyle::Button.resolve(ui.style());
    let plain = ui.visuals().text_color();
    let text = ui.painter().layout_no_wrap(name.to_owned(), font, plain);
    let size = vec2(text.size().x + 2.0 * PADDING, ui.spacing().interact_size.y);
    // `Tab` ne s'arrête que sur l'onglet affiché : les flèches mènent aux autres.
    let sense = if is_current {
        Sense::click()
    } else {
        Sense::CLICK
    };
    let (place, response) = ui.allocate_exact_size(size, sense);
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    response.widget_info(|| WidgetInfo::selected(Role::Tab, true, is_current, name));

    let (visuals, painter) = (ui.visuals(), ui.painter());
    let color = if is_current || response.hovered() {
        plain
    } else {
        visuals.weak_text_color()
    };
    let at = place.center() - text.size() / 2.0;
    painter.galley_with_override_text_color(at, text, color);
    if is_current {
        let top = pos2(place.left(), place.bottom() - MARK_HEIGHT);
        let mark = Rect::from_min_max(top, place.max);
        painter.rect_filled(mark, 0.0, visuals.selection.bg_fill);
    }
    if response.has_focus() {
        let edge = visuals.widgets.active.bg_stroke;
        let inside = place.shrink2(vec2(2.0, 4.0));
        painter.rect_stroke(inside, RADIUS, edge, StrokeKind::Inside);
    }
    response
}
