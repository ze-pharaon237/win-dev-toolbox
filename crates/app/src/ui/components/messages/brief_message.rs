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
    is_error: bool,
}

impl BriefMessage {
    pub fn new(ctx: &Context, text: &str) -> Self {
        Self::lasting(ctx, text, DURATION)
    }

    /// Ce que je viens de demander n'a pas pu se faire.
    pub fn error(ctx: &Context, text: &str) -> Self {
        Self {
            is_error: true,
            ..Self::new(ctx, text)
        }
    }

    /// `duration` : en secondes.
    pub fn lasting(ctx: &Context, text: &str, duration: f64) -> Self {
        Self {
            text: text.to_owned(),
            end: ctx.input(|input| input.time) + duration,
            is_error: false,
        }
    }

    /// Rend faux quand le message a fini son temps.
    pub fn show(&self, ctx: &Context) -> bool {
        self.show_content(ctx, None).is_some()
    }

    /// Avec un bouton. Rend vrai s'il est cliqué, et rien quand le message a fini son temps.
    pub fn show_with_button(&self, ctx: &Context, button: &str) -> Option<bool> {
        self.show_content(ctx, Some(button))
    }

    fn show_content(&self, ctx: &Context, button: Option<&str>) -> Option<bool> {
        let left = self.end - ctx.input(|input| input.time);
        if left <= 0.0 {
            return None;
        }
        ctx.request_repaint_after(Duration::from_secs_f64(left));
        let visuals = ctx.global_style().visuals.clone();
        let (icon, color) = if self.is_error {
            (icons::X_CIRCLE, visuals.error_fg_color)
        } else {
            (icons::CHECK, theme::success(&visuals))
        };
        let frame = Frame::new()
            .fill(visuals.window_fill)
            .stroke((1.0, color))
            .corner_radius(style::CARD_RADIUS)
            .inner_margin(PADDING);
        let mut is_clicked = false;
        Area::new(Id::unique("brief_message"))
            .order(Order::Foreground)
            .anchor(Align2::RIGHT_BOTTOM, vec2(-GAP, -GAP))
            // Sans bouton, il laisse passer les clics.
            .interactable(button.is_some())
            .show(ctx, |ui| {
                frame.show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(icon).color(color));
                        ui.label(&self.text);
                        if let Some(button) = button {
                            is_clicked = ui.button(button).clicked();
                        }
                    });
                });
            });
        Some(is_clicked)
    }
}
