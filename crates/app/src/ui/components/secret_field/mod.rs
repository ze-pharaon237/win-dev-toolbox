//! Le champ d'un mot de passe (RG-769) : des points, et rien d'autre. Un champ d'egui garderait le texte dans
//! son historique de `Ctrl` + `Z`. Celui-ci s'écrit et s'efface par la fin, sans curseur à déplacer.

use eframe::egui::{
    Context, CursorIcon, Event, EventFilter, Key, Response, Sense, StrokeKind, Ui, WidgetInfo,
    accesskit::Role, pos2, vec2,
};
use zeroize::Zeroize as _;

use crate::core::secret::Secret;

#[cfg(test)]
#[path = "secret_field_test.rs"]
mod secret_field_test;

const PADDING: f32 = 8.0;
const DOT: f32 = 3.0;
const DOT_STEP: f32 = 10.0;
const CARET_WIDTH: f32 = 1.5;

/// `name` : affiché au-dessus, et lu par un lecteur d'écran. Jamais le nombre de caractères.
pub fn show(ui: &mut Ui, name: &str, secret: &mut Secret) -> Response {
    ui.label(name);
    let height = ui.spacing().interact_size.y;
    let size = vec2(ui.available_width(), height);
    let (place, response) = ui.allocate_exact_size(size, Sense::click());
    let response = response.on_hover_cursor(CursorIcon::Text);
    if response.clicked() {
        response.request_focus();
    }
    let has_keyboard = response.has_focus();
    if has_keyboard {
        // Les flèches ne quittent pas le champ. Tab passe au suivant.
        let filter = EventFilter {
            horizontal_arrows: true,
            vertical_arrows: true,
            ..EventFilter::default()
        };
        ui.memory_mut(|memory| memory.set_focus_lock_filter(response.id, filter));
        type_in(ui.ctx(), secret);
    }
    let is_enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::labeled(Role::PasswordInput, is_enabled, name));

    let visuals = ui.visuals();
    let look = if has_keyboard {
        visuals.widgets.active
    } else {
        visuals.widgets.inactive
    };
    let painter = ui.painter().with_clip_rect(place);
    painter.rect(
        place,
        look.corner_radius,
        visuals.text_edit_bg_color(),
        look.bg_stroke,
        StrokeKind::Inside,
    );
    // Un long mot de passe ne montre que ce qui tient : sa longueur reste discrète.
    let room = ((place.width() - 2.0 * PADDING) / DOT_STEP) as usize;
    let count = secret.count().min(room.saturating_sub(1));
    let start = pos2(place.left() + PADDING, place.center().y);
    for index in 0..count {
        let center = start + vec2(DOT + index as f32 * DOT_STEP, 0.0);
        painter.circle_filled(center, DOT, visuals.text_color());
    }
    if has_keyboard {
        let x = start.x + count as f32 * DOT_STEP;
        let line = place.y_range().shrink(6.0);
        painter.vline(x, line, (CARET_WIDTH, visuals.text_color()));
    }
    response
}

/// Ce que je viens de taper. egui en garde deux copies jusqu'à l'image suivante : elles sont effacées ici.
fn type_in(ctx: &Context, secret: &mut Secret) {
    ctx.input_mut(|input| {
        for event in &mut input.events {
            match event {
                Event::Text(text) | Event::Paste(text) => {
                    secret.push(text);
                    text.zeroize();
                }
                Event::Key {
                    key: Key::Backspace,
                    pressed: true,
                    modifiers,
                    ..
                } => {
                    if modifiers.command || modifiers.alt {
                        secret.clear();
                    } else {
                        secret.pop();
                    }
                }
                Event::Key {
                    key: Key::Delete,
                    pressed: true,
                    ..
                } => secret.clear(),
                _ => {}
            }
        }
        for event in &mut input.raw.events {
            if let Event::Text(text) | Event::Paste(text) = event {
                text.zeroize();
            }
        }
    });
}
