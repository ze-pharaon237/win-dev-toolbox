//! Le message en bas à droite, quand un traitement se termine pendant que je suis ailleurs (RG-31,
//! RG-320).

use std::time::Duration;

use eframe::egui::{Align2, Area, Button, Id, Order, Ui, vec2};

use super::notification_text;
use crate::{
    core::{i18n::Language, notifications::Notifications},
    system::window,
    ui::style,
};

const MAX_WIDTH: f32 = 360.0;
/// Entre le message et les bords de la fenêtre.
const GAP: f32 = 16.0;
const PADDING: [f32; 2] = [16.0, 12.0];

/// Rend l'outil à ouvrir si le message est cliqué.
pub fn show(ui: &Ui, notifications: &mut Notifications, language: Language) -> Option<usize> {
    let ctx = ui.ctx();
    let is_in_front = window::is_in_front(ctx);
    let now = ctx.input(|input| input.time);
    let (notification, left) = notifications.follow_message(now, is_in_front)?;
    if is_in_front {
        // Sinon, le retour de la fenêtre redessine tout.
        ctx.request_repaint_after(Duration::from_secs_f64(left));
    }
    let area = Area::new(Id::unique("notification_message"))
        .order(Order::Foreground)
        .anchor(Align2::RIGHT_BOTTOM, vec2(-GAP, -GAP));
    let clicked = area.show(ctx, |ui| {
        ui.set_max_width(MAX_WIDTH);
        ui.spacing_mut().button_padding = PADDING.into();
        let see = &language.texts().notifications.see_result;
        let text = notification_text::lay_out(ui, notification, language, Some(see));
        ui.add(Button::new(text).wrap().corner_radius(style::CARD_RADIUS))
            .clicked()
    });
    clicked.inner.then_some(notification.tool)
}
