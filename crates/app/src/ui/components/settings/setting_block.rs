//! Un groupe de réglages : son titre, puis ses interrupteurs et ses cartes (ADR 0052, RG-496, RG-743).

use eframe::egui::{Label, RichText, Ui, Widget as _, WidgetInfo, accesskit::Role};

use crate::ui::style;

const TITLE_SIZE: f32 = 12.0;
const LETTER_SPACING: f32 = 1.0;

pub fn show<R>(ui: &mut Ui, title: &str, content: impl FnOnce(&mut Ui) -> R) -> R {
    small_title(ui, title);
    let shown = content(ui);
    // L'espace avant le groupe suivant.
    ui.add_space(style::SECTION_SPACING);
    shown
}

/// Petit, gris et en capitales. Aussi le nom d'une colonne d'un tableau.
pub fn small_title(ui: &mut Ui, title: &str) {
    let label = Label::new(small_text(title)).extend().ui(ui);
    // Un lecteur d'écran peut épeler un mot en capitales.
    label.widget_info(|| WidgetInfo::labeled(Role::Label, true, title));
}

pub fn small_text(title: &str) -> RichText {
    RichText::new(title.to_uppercase())
        .size(TITLE_SIZE)
        .family(style::bold())
        .extra_letter_spacing(LETTER_SPACING)
        .weak()
}
