//! La page Réglages (F-10). Pour l'instant le thème et la langue, sans enregistrement (ADR 0004).

use eframe::egui::{Align, Button, Frame, Layout, Margin, RichText, Theme, Ui};

use crate::{APP_NAME, i18n::Language, style};

const MAX_WIDTH: f32 = 720.0;
const ROW_PADDING: Margin = Margin::symmetric(16, 12);

/// RG-36 : un choix s'applique tout de suite.
pub fn show(ui: &mut Ui, language: &mut Language) {
    let texts = &language.texts().settings;
    ui.set_max_width(MAX_WIDTH);
    ui.heading(&texts.title);
    ui.add_space(style::SECTION_SPACING);
    ui.label(RichText::new(&texts.appearance).size(style::SECTION_TITLE_SIZE));

    let current = ui.ctx().theme();
    let themes = [(Theme::Light, &*texts.light), (Theme::Dark, &*texts.dark)];
    if let Some(theme) = row(ui, &texts.theme, &texts.theme_help, current, themes) {
        ui.ctx().set_theme(theme);
    }

    let languages = Language::ALL.map(|choice| (choice, &*choice.texts().language_name));
    let (name, help) = (&texts.language, &texts.language_help);
    if let Some(choice) = row(ui, name, help, *language, languages) {
        *language = choice;
    }

    ui.add_space(style::SECTION_SPACING);
    ui.weak(format!("{APP_NAME}, v{}", env!("CARGO_PKG_VERSION")));
}

/// Une ligne : le nom et l'aide à gauche, les choix à droite. Rend le choix cliqué.
fn row<T: Copy + PartialEq, const N: usize>(
    ui: &mut Ui,
    name: &str,
    help: &str,
    current: T,
    choices: [(T, &str); N],
) -> Option<T> {
    let mut clicked = None;
    Frame::new()
        .fill(ui.visuals().window_fill)
        .stroke(ui.visuals().window_stroke)
        .corner_radius(style::CARD_RADIUS)
        .inner_margin(ROW_PADDING)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(name);
                    ui.weak(help);
                });
                // De droite à gauche : la liste est donc parcourue à l'envers.
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    for (value, label) in choices.into_iter().rev() {
                        let button = Button::selectable(value == current, label);
                        if ui.add(button.frame_when_inactive(true)).clicked() {
                            clicked = Some(value);
                        }
                    }
                });
            });
        });
    clicked
}
