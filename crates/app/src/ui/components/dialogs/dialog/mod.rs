//! Une fenêtre de question au milieu de l'appli. Le reste ne répond plus tant qu'elle est ouverte.

use eframe::egui::{Align, Button, Context, Frame, Id, Layout, Margin, Modal, RichText, Ui, vec2};

use crate::ui::{style, theme::Color};

#[cfg(test)]
#[path = "dialog_test.rs"]
mod dialog_test;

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
    let buttons = buttons.map(|(value, text)| (value, text, None));
    show_choices(ctx, title, WIDTH, buttons, cancel, body)
}

/// RG-713 : la même, quand son premier bouton supprime. Il est rempli en rouge.
pub fn show_removal<T: Copy, const COUNT: usize>(
    ctx: &Context,
    title: &str,
    buttons: [(T, &str); COUNT],
    cancel: T,
    body: impl FnOnce(&mut Ui),
) -> Option<T> {
    let visuals = &ctx.global_style().visuals;
    let main = (visuals.error_fg_color, visuals.panel_fill);
    let buttons = buttons.map(|(value, text)| (value, text, None));
    draw(ctx, title, WIDTH, main, buttons, cancel, body)
}

/// Comme `show`, avec une autre largeur. Un bouton suivi d'une raison est grisé, et la montre au survol.
pub fn show_choices<T: Copy, const COUNT: usize>(
    ctx: &Context,
    title: &str,
    width: f32,
    buttons: [(T, &str, Option<&str>); COUNT],
    cancel: T,
    body: impl FnOnce(&mut Ui),
) -> Option<T> {
    let selection = ctx.global_style().visuals.selection;
    let main = (selection.bg_fill, selection.stroke.color);
    draw(ctx, title, width, main, buttons, cancel, body)
}

/// `main` : le fond et le texte du bouton principal.
fn draw<T: Copy, const COUNT: usize>(
    ctx: &Context,
    title: &str,
    width: f32,
    main: (Color, Color),
    buttons: [(T, &str, Option<&str>); COUNT],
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
        ui.set_width(width);
        ui.label(RichText::new(title).size(style::SECTION_TITLE_SIZE));
        body(ui);
        ui.add_space(style::SECTION_SPACING);
        let mut clicked = None;
        // fix-0006 : une ligne, pas toute la hauteur que la fenêtre précédente avait prise.
        let row = vec2(ui.available_width(), ui.spacing().interact_size.y);
        ui.allocate_ui_with_layout(row, Layout::right_to_left(Align::Center), |ui| {
            for (index, (value, text, problem)) in buttons.into_iter().enumerate() {
                let button = if index == 0 {
                    Button::new(RichText::new(text).color(main.1)).fill(main.0)
                } else {
                    Button::new(text)
                };
                let mut response = ui.add_enabled(problem.is_none(), button);
                if let Some(problem) = problem {
                    response = response.on_disabled_hover_text(problem);
                }
                if response.clicked() {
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
