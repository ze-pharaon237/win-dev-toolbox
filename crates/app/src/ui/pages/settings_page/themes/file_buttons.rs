//! « Importer », « Exporter » et « Actualiser », au-dessus de la liste des thèmes (RG-596).

use eframe::egui::{Button, Ui};
use egui_phosphor::regular as icons;

use super::ThemeEditing;
use crate::{
    core::{
        i18n::ThemeTexts,
        themes::{CustomTheme, Rubric},
    },
    system::file_dialog,
};

const EXTENSION: &str = "toml";

/// De droite à gauche. Rend vrai pour « Actualiser ».
pub fn show(
    ui: &mut Ui,
    editing: &mut ThemeEditing,
    active: Option<&CustomTheme>,
    rubrics: &[Rubric<'_>],
    texts: &ThemeTexts,
) -> bool {
    let reload = format!("{} {}", icons::ARROWS_CLOCKWISE, texts.reload);
    let reload = ui.button(reload).on_hover_text(&texts.reload_help);

    let is_free = !editing.files.is_working();
    let export = format!("{} {}", icons::UPLOAD_SIMPLE, texts.export);
    let mut response = ui.add_enabled(is_free && active.is_some(), Button::new(export));
    if active.is_none() {
        response = response.on_disabled_hover_text(&texts.export_disabled);
    }
    if let Some(theme) = active
        && response.clicked()
    {
        let filter = texts.file_type.clone();
        let proposed = format!("{}.{EXTENSION}", file_dialog::allowed_name(&theme.name));
        let content = theme.to_commented_toml(rubrics);
        editing.start_export(ui.ctx(), content, move || {
            file_dialog::pick_new_file(&filter, EXTENSION, &proposed)
        });
    }

    let can_save = editing.themes.can_save();
    let import = format!("{} {}", icons::DOWNLOAD_SIMPLE, texts.import);
    let mut response = ui.add_enabled(is_free && can_save, Button::new(import));
    if !can_save {
        // RG-611
        response = response.on_disabled_hover_text(&texts.read_only);
    }
    if response.clicked() {
        let filter = texts.file_type.clone();
        editing.start_import(ui.ctx(), move || {
            file_dialog::pick_file(&filter, &[EXTENSION])
        });
    }
    reload.clicked()
}
