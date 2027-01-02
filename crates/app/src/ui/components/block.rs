//! Un bloc d'une page : une carte avec son titre, ses boutons et son contenu (RG-497, RG-498).

use eframe::egui::{Id, Label, Rect, RichText, StrokeKind, Ui, UiBuilder};

use super::sides::{self, Side};
use crate::ui::style;

/// Entre le bord de la carte et son contenu.
pub const PADDING: f32 = 10.0;
/// RG-498 : des boutons étroits, pour tenir à côté du titre dans la carte la moins large.
const BUTTON_PADDING: f32 = 5.0;
const BUTTON_GAP: f32 = 4.0;

/// Un bloc : son titre, ses boutons sur la même ligne, et son contenu dessous.
/// `buttons` les ajoute de gauche à droite, le cadenas en dernier (RG-150). `body` reçoit
/// l'identifiant du titre, qui nomme le champ pour un lecteur d'écran. Le titre peut avoir une couleur.
pub fn show(
    ui: &mut Ui,
    area: Rect,
    title: impl Into<RichText>,
    buttons: impl FnOnce(&mut Ui),
    body: impl FnOnce(&mut Ui, Id),
) {
    let text = title.into();
    let salt = text.text().to_owned();
    frame(ui, area, &salt, |ui| {
        let title = title_line(ui, |ui| self::title(ui, text), buttons);
        body(ui, title);
    });
}

/// La carte d'un bloc. L'appelant ajoute sa ligne de titre, puis son contenu.
pub fn frame(ui: &mut Ui, area: Rect, salt: &str, content: impl FnOnce(&mut Ui)) {
    // Le champ n'a pas de cadre : c'est la bordure de la carte qui montre où est le clavier.
    let has_keyboard = has_keyboard(ui, area);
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
        .id_salt(salt);
    ui.scope_builder(inside, |ui| {
        ui.shrink_clip_rect(area);
        content(ui);
    });
}

/// `left` a la place que les boutons laissent (RG-540) : le titre, et ce qui le suit. Les boutons sont
/// contre le bord droit.
pub fn title_line<R>(
    ui: &mut Ui,
    left: impl FnOnce(&mut Ui) -> R,
    buttons: impl FnOnce(&mut Ui),
) -> R {
    let (mut left, mut buttons, mut result) = (Some(left), Some(buttons), None);
    ui.horizontal(|ui| {
        sides::show(ui, |ui, side| match side {
            Side::Left => result = left.take().map(|left| left(ui)),
            Side::Right => {
                ui.spacing_mut().button_padding.x = BUTTON_PADDING;
                ui.spacing_mut().item_spacing.x = BUTTON_GAP;
                if let Some(buttons) = buttons.take() {
                    buttons(ui);
                }
            }
        });
    });
    result.expect("the left side is always shown")
}

pub fn title(ui: &mut Ui, text: impl Into<RichText>) -> Id {
    let text = text.into().size(style::SECTION_TITLE_SIZE);
    ui.add(Label::new(text).selectable(false).truncate()).id
}

/// L'élément qui a le clavier est dans cette zone.
pub fn has_keyboard(ui: &Ui, area: Rect) -> bool {
    ui.memory(|memory| memory.focused())
        .and_then(|id| ui.ctx().read_response(id))
        .is_some_and(|response| area.contains(response.interact_rect.center()))
}
