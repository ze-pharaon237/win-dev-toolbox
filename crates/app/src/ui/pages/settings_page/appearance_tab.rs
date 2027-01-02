//! L'onglet « Général » d'Apparence : les thèmes, la langue et le zoom.

use eframe::egui::Ui;

use super::{
    rubrics,
    themes::{ThemeEditing, theme_list},
};
use crate::{
    core::{
        i18n::{Language, Texts},
        settings::Settings,
        zoom,
    },
    tools::Tool,
    ui::components::{
        number_picker::NumberPicker,
        settings::setting_row::{choices, default_button, row},
    },
};

pub fn show(
    ui: &mut Ui,
    settings: &mut Settings,
    editing: &mut ThemeEditing,
    tools: &[Box<dyn Tool>],
    language: Language,
) {
    let texts = &language.texts().settings;
    theme_list::show(ui, editing, settings, &rubrics(tools, language), language);
    let languages = Language::ALL.map(|choice| (choice, &*choice.texts().language_name));
    let (name, help) = (&texts.language, &texts.language_help);
    if let Some(choice) = choices(ui, name, help, language, languages) {
        settings.language = Some(choice);
    }
    show_zoom(ui, settings, language.texts());
}

/// RG-693
fn show_zoom(ui: &mut Ui, settings: &mut Settings, texts: &Texts) {
    let (by_default, texts) = (&texts.common.by_default, &texts.settings);
    row(ui, &texts.zoom, &texts.zoom_help, |ui| {
        // De droite à gauche.
        let is_default = settings.zoom == zoom::PLAIN;
        if default_button(ui, by_default, &texts.zoom, is_default) {
            settings.zoom = zoom::PLAIN;
        }
        let picker = NumberPicker {
            value: settings.zoom.into(),
            limits: zoom::LEAST.into()..=zoom::MOST_APP.into(),
            step: zoom::STEP.into(),
            units: ["%"; 2],
            less: &texts.zoom_out,
            more: &texts.zoom_in,
        };
        let chosen = picker.show(ui, &texts.zoom);
        if let Some(zoom) = chosen.and_then(|zoom| u16::try_from(zoom).ok()) {
            settings.zoom = zoom;
        }
    });
}
