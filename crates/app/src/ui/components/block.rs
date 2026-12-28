//! Un bloc d'une page : son titre, ses boutons et son contenu (RG-139).

use eframe::egui::{Align, Id, Label, Layout, Rect, RichText, Ui, UiBuilder};

use crate::ui::style;

/// Un bloc : son titre, ses boutons sur la même ligne, et son contenu dessous.
/// `fixed` reste toujours visible, à droite (RG-150). `body` reçoit l'identifiant du titre, qui nomme le champ pour un lecteur d'écran.
pub fn show(
    ui: &mut Ui,
    area: Rect,
    title: &str,
    fixed: impl FnOnce(&mut Ui),
    buttons: impl FnOnce(&mut Ui),
    body: impl FnOnce(&mut Ui, Id),
) {
    // RG-139 : au survol, ou quand le clavier est dans le bloc.
    let has_keyboard = ui
        .memory(|memory| memory.focused())
        .and_then(|id| ui.ctx().read_response(id))
        .is_some_and(|response| area.contains(response.interact_rect.center()));
    let shows_buttons = has_keyboard || ui.rect_contains_pointer(area);

    ui.scope_builder(UiBuilder::new().max_rect(area).id_salt(title), |ui| {
        ui.shrink_clip_rect(area);
        let title = ui
            .horizontal(|ui| {
                let text = RichText::new(title).size(style::SECTION_TITLE_SIZE);
                let title = ui.add(Label::new(text).selectable(false));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    fixed(ui);
                    // Invisibles mais présents : leur place est réservée, et la touche Tab les trouve.
                    if !shows_buttons {
                        ui.set_opacity(0.0);
                    }
                    buttons(ui);
                });
                title.id
            })
            .inner;
        body(ui, title);
    });
}
