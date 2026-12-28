//! Une fenêtre de question au milieu de l'appli. Le reste ne répond plus tant qu'elle est ouverte.

use eframe::egui::{Align, Button, Context, Frame, Id, Layout, Margin, Modal, RichText, Ui};

use crate::ui::style;

const WIDTH: f32 = 440.0;
const PADDING: Margin = Margin::same(20);

/// Le premier bouton est le choix principal, à droite. Échap ou un clic en dehors rend `cancel`.
pub fn show<T: Copy, const COUNT: usize>(
    ctx: &Context,
    title: &str,
    buttons: [(T, &str); COUNT],
    cancel: T,
    body: impl FnOnce(&mut Ui),
) -> Option<T> {
    let visuals = ctx.global_style().visuals.clone();
    let frame = Frame::new()
        .fill(visuals.window_fill)
        .stroke(visuals.window_stroke)
        .corner_radius(style::CARD_RADIUS)
        .inner_margin(PADDING);
    let modal = Modal::new(Id::unique("dialog")).frame(frame);
    let response = modal.show(ctx, |ui| {
        ui.set_width(WIDTH);
        ui.label(RichText::new(title).size(style::SECTION_TITLE_SIZE));
        body(ui);
        ui.add_space(style::SECTION_SPACING);
        let mut clicked = None;
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            for (index, (value, text)) in buttons.into_iter().enumerate() {
                let button = if index == 0 {
                    let text = RichText::new(text).color(visuals.selection.stroke.color);
                    Button::new(text).fill(visuals.selection.bg_fill)
                } else {
                    Button::new(text)
                };
                if ui.add(button).clicked() {
                    clicked = Some(value);
                }
            }
        });
        clicked
    });
    response
        .inner
        .or_else(|| response.should_close().then_some(cancel))
}
