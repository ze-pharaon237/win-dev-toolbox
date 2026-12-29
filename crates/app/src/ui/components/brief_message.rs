//! Un message qui s'efface tout seul, en bas à droite (RG-273). Il ne va pas dans la cloche.

use std::time::Duration;

use eframe::egui::{Align2, Area, Context, Frame, Id, Margin, Order, RichText, vec2};
use egui_phosphor::regular as icons;

use crate::ui::{style, theme};

const DURATION: f64 = 3.0;
const PADDING: Margin = Margin::symmetric(16, 12);
/// Entre le message et les bords de la fenêtre.
const GAP: f32 = 16.0;

pub struct BriefMessage {
    text: String,
    /// En secondes, à l'horloge d'egui.
    end: f64,
}

impl BriefMessage {
    pub fn new(ctx: &Context, text: &str) -> Self {
        Self {
            text: text.to_owned(),
            end: ctx.input(|input| input.time) + DURATION,
        }
    }

    /// Rend faux quand le message a fini son temps.
    pub fn show(&self, ctx: &Context) -> bool {
        let left = self.end - ctx.input(|input| input.time);
        if left <= 0.0 {
            return false;
        }
        ctx.request_repaint_after(Duration::from_secs_f64(left));
        let visuals = ctx.global_style().visuals.clone();
        let color = theme::success(&visuals);
        let frame = Frame::new()
            .fill(visuals.window_fill)
            .stroke((1.0, color))
            .corner_radius(style::CARD_RADIUS)
            .inner_margin(PADDING);
        Area::new(Id::unique("brief_message"))
            .order(Order::Foreground)
            .anchor(Align2::RIGHT_BOTTOM, vec2(-GAP, -GAP))
            // Il laisse passer les clics.
            .interactable(false)
            .show(ctx, |ui| {
                frame.show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(icons::CHECK).color(color));
                        ui.label(&self.text);
                    });
                });
            });
        true
    }
}
