//! Une ligne en deux parties : la droite contre le bord, et la gauche dans la place qui reste. Les éléments
//! sont créés dans l'ordre de l'écran, que la touche Tab suit (RG-543).

use eframe::egui::{Align, Layout, Ui, vec2};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

/// À appeler dans une ligne. `content` est appelé pour la gauche, puis pour la droite.
pub fn show(ui: &mut Ui, mut content: impl FnMut(&mut Ui, Side)) {
    // La largeur de la droite n'est connue qu'une fois dessinée : celle de l'image précédente sert.
    let id = ui.next_auto_id().with("right_side");
    let known: f32 = ui.data(|data| data.get_temp(id)).unwrap_or_default();
    let width = ui.available_width() - known - ui.spacing().item_spacing.x;
    let width = width.max(0.0);
    let size = vec2(width, ui.available_height());
    ui.allocate_ui_with_layout(size, Layout::left_to_right(Align::Center), |ui| {
        ui.set_min_width(width);
        content(ui, Side::Left);
    });
    let right = ui.scope(|ui| content(ui, Side::Right)).response;
    let right = right.rect.width();
    if (right - known).abs() > 0.5 {
        ui.data_mut(|data| data.insert_temp(id, right));
        ui.ctx().request_repaint();
    }
}
