//! Le zoom de toute l'appli (F-95). Ses raccourcis remplacent ceux d'egui, qui vont jusqu'à 500 % : la
//! fenêtre n'a alors plus la place de s'afficher.

use eframe::egui::{Context, gui_zoom::kb_shortcuts};

use crate::core::zoom::{self, ZoomMove};

/// `percent` : celui des réglages (RG-694). egui l'applique à l'image suivante.
pub fn apply(ctx: &Context, percent: u16) {
    ctx.options_mut(|options| options.zoom_with_keyboard = false);
    ctx.set_zoom_factor(zoom::factor(percent));
}

/// Le raccourci tapé, s'il y en a un. Il n'agit alors nulle part ailleurs : une note qui a le clavier le
/// prend avant l'appli (RG-685).
pub fn take_key(ctx: &Context) -> Option<ZoomMove> {
    let shortcuts = [
        (kb_shortcuts::ZOOM_RESET, ZoomMove::Reset),
        (kb_shortcuts::ZOOM_IN, ZoomMove::In),
        (kb_shortcuts::ZOOM_IN_SECONDARY, ZoomMove::In),
        (kb_shortcuts::ZOOM_OUT, ZoomMove::Out),
    ];
    let mut shortcuts = shortcuts.into_iter();
    let taken =
        shortcuts.find(|(shortcut, _)| ctx.input_mut(|input| input.consume_shortcut(shortcut)));
    taken.map(|(_, zoom)| zoom)
}
