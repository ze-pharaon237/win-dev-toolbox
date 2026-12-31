//! Un bloc d'une page : une carte avec son titre, ses boutons et son contenu (RG-497, RG-498).

use eframe::egui::{
    Align, Id, Label, Layout, Rect, RichText, Separator, StrokeKind, Ui, UiBuilder,
};

use crate::ui::style;

/// Entre le bord de la carte et son contenu.
pub const PADDING: f32 = 10.0;
/// RG-498 : des boutons étroits, pour tenir à côté du titre dans la carte la moins large.
const BUTTON_PADDING: f32 = 5.0;
const BUTTON_GAP: f32 = 4.0;

/// Un bloc : son titre, ses boutons sur la même ligne, et son contenu dessous.
/// `buttons` les ajoute de droite à gauche, en commençant par le cadenas (RG-150). `body` reçoit
/// l'identifiant du titre, qui nomme le champ pour un lecteur d'écran. Le titre peut avoir une couleur.
pub fn show(
    ui: &mut Ui,
    area: Rect,
    title: impl Into<RichText>,
    buttons: impl FnOnce(&mut Ui),
    body: impl FnOnce(&mut Ui, Id),
) {
    let title = title.into();
    // Le champ n'a pas de cadre : c'est la bordure de la carte qui montre où est le clavier.
    let has_keyboard = ui
        .memory(|memory| memory.focused())
        .and_then(|id| ui.ctx().read_response(id))
        .is_some_and(|response| area.contains(response.interact_rect.center()));
    let visuals = ui.visuals();
    let edge = if has_keyboard {
        visuals.widgets.active.bg_stroke
    } else {
        visuals.window_stroke
    };
    let (radius, fill) = (style::CARD_RADIUS, visuals.window_fill);
    ui.painter()
        .rect(area, radius, fill, edge, StrokeKind::Inside);

    let inside = UiBuilder::new()
        .max_rect(area.shrink(PADDING))
        .id_salt(title.text());
    ui.scope_builder(inside, |ui| {
        ui.shrink_clip_rect(area);
        let title = ui
            .horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.scope(|ui| {
                        ui.spacing_mut().button_padding.x = BUTTON_PADDING;
                        ui.spacing_mut().item_spacing.x = BUTTON_GAP;
                        buttons(ui);
                    });
                    // RG-540 : le titre a la place qui reste.
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        let text = title.size(style::SECTION_TITLE_SIZE);
                        ui.add(Label::new(text).selectable(false).truncate()).id
                    })
                    .inner
                })
                .inner
            })
            .inner;
        separator(ui);
        body(ui, title);
    });
}

/// Un trait d'un bord à l'autre de la carte, entre deux parties d'un bloc (RG-497, RG-548).
pub fn separator(ui: &mut Ui) {
    ui.add(Separator::default().horizontal().spacing(1.0).grow(PADDING));
}
