//! Le groupe « Bloc-notes » de la page Réglages (RG-397, RG-398). Le reste vient en livraison 4.

use eframe::egui::Ui;

use crate::{
    tools::notepad::{NotepadTool, domain::shortcuts::HeldKey, texts::Texts},
    ui::components::setting_row::choices,
};

impl NotepadTool {
    pub(in crate::tools::notepad) fn show_settings_group(&mut self, ui: &mut Ui, texts: &Texts) {
        let keys = |off| {
            HeldKey::ALL.map(|key| match key {
                HeldKey::Alt => (key, &*texts.alt),
                HeldKey::Ctrl => (key, &*texts.ctrl),
                HeldKey::Off => (key, off),
            })
        };
        let settings = &mut self.settings;
        let (name, help) = (&texts.shortcut_key, &texts.shortcut_key_help);
        let shortcut_keys = keys(&*texts.shortcuts_off);
        if let Some(key) = choices(ui, name, help, settings.shortcut_key, shortcut_keys) {
            settings.shortcut_key = key;
        }
        let (name, help) = (&texts.move_key, &texts.move_key_help);
        if let Some(key) = choices(ui, name, help, settings.move_key, keys(&texts.move_off)) {
            settings.move_key = key;
        }
    }
}
