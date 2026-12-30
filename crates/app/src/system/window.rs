//! Ce que Windows ne fait plus sans sa barre de titre : bords et ombre (RG-64).

use eframe::egui::{
    self, CursorIcon, Id, Pos2, Rect, ResizeDirection, Sense, Ui, UserAttentionType,
    ViewportCommand, pos2,
};

#[cfg(test)]
#[path = "window_test.rs"]
mod window_test;

/// Largeur de la zone à attraper sur les bords, et de celle des coins.
const EDGE: f32 = 5.0;
const CORNER: f32 = 12.0;

pub fn is_maximized(ui: &Ui) -> bool {
    ui.input(|input| input.viewport().maximized.unwrap_or(false))
}

/// RG-05 : un second lancement ramène cette fenêtre devant, même réduite. Appelé depuis un autre fil.
pub fn bring_to_front(ctx: &egui::Context) {
    // Dans cet ordre : Windows ignore la demande pour une fenêtre encore réduite.
    ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
    ctx.send_viewport_cmd(ViewportCommand::Focus);
}

/// RG-31, RG-321 : ni réduite, ni derrière une autre. Vrai si Windows ne le dit pas.
pub fn is_in_front(ctx: &egui::Context) -> bool {
    ctx.input(|input| {
        let window = input.viewport();
        window.focused != Some(false) && window.minimized != Some(true)
    })
}

/// RG-34 : l'icône de la barre des tâches clignote, jusqu'au retour de la fenêtre au premier plan.
pub fn ask_for_attention(ctx: &egui::Context) {
    let attention = UserAttentionType::Informational;
    ctx.send_viewport_cmd(ViewportCommand::RequestUserAttention(attention));
}

/// RG-64 : tirer un bord ou un coin redimensionne la fenêtre. À appeler en dernier, pour passer
/// devant le contenu. Une fenêtre agrandie n'a pas de bord à tirer.
pub fn resize_from_edges(ui: &mut Ui, window: Rect) {
    if is_maximized(ui) {
        return;
    }
    for (index, (zone, direction, cursor)) in edges(window).into_iter().enumerate() {
        // Sans FOCUSABLE : la touche Tab ne s'arrête pas sur les bords.
        let response = ui
            .interact(zone, Id::unique(("window_edge", index)), Sense::DRAG)
            .on_hover_and_drag_cursor(cursor);
        if response.drag_started() {
            let command = ViewportCommand::BeginResize(direction);
            ui.ctx().send_viewport_cmd(command);
        }
    }
}

/// Les quatre bords, puis les quatre coins, qui passent devant.
fn edges(window: Rect) -> [(Rect, ResizeDirection, CursorIcon); 8] {
    use ResizeDirection::*;

    let Rect { min, max } = window;
    let zone = |x0, y0, x1, y1| Rect::from_min_max(pos2(x0, y0), pos2(x1, y1));
    let corner = |at: Pos2| Rect::from_center_size(at, [2.0 * CORNER; 2].into()).intersect(window);
    [
        (
            zone(min.x, min.y, max.x, min.y + EDGE),
            North,
            CursorIcon::ResizeVertical,
        ),
        (
            zone(min.x, max.y - EDGE, max.x, max.y),
            South,
            CursorIcon::ResizeVertical,
        ),
        (
            zone(min.x, min.y, min.x + EDGE, max.y),
            West,
            CursorIcon::ResizeHorizontal,
        ),
        (
            zone(max.x - EDGE, min.y, max.x, max.y),
            East,
            CursorIcon::ResizeHorizontal,
        ),
        (corner(min), NorthWest, CursorIcon::ResizeNwSe),
        (corner(max), SouthEast, CursorIcon::ResizeNwSe),
        (
            corner(pos2(max.x, min.y)),
            NorthEast,
            CursorIcon::ResizeNeSw,
        ),
        (
            corner(pos2(min.x, max.y)),
            SouthWest,
            CursorIcon::ResizeNeSw,
        ),
    ]
}

/// Sans barre Windows, l'ombre et les coins arrondis de Windows 11 sont à demander.
#[cfg(windows)]
pub fn add_shadow(cc: &eframe::CreationContext<'_>) {
    use winit::platform::windows::{CornerPreference, WindowExtWindows as _};

    if let Some(window) = cc.winit_window() {
        window.set_undecorated_shadow(true);
        window.set_corner_preference(CornerPreference::Round);
    }
}

#[cfg(not(windows))]
pub fn add_shadow(_cc: &eframe::CreationContext<'_>) {}
