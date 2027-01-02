//! Ce que les tests de toute l'appli partagent (fix-0008). Compilé seulement pour les tests, et ne
//! connaît aucun outil.

use std::sync::Arc;

use eframe::egui::Ui;

use crate::{
    core::{
        i18n::Language,
        logger::Logger,
        settings::Settings,
        theme_contrast::{LEAST, contrast},
        themes::{NativeTheme, Role},
    },
    system::folder::AppFolder,
    tools::Tool,
};

pub use self::{
    dropped_file::FakeDrop,
    random::{PIECES, Random},
    test_folder::TestFolder,
    tool_window::{Drawn, ToolWindow, WindowBuilder, each_shape},
};

pub mod pointer;

mod dropped_file;
mod random;
mod test_folder;
mod tool_window;

/// Tous les onglets des réglages d'un outil, les uns sous les autres (RG-705).
pub fn show_all_settings(ui: &mut Ui, tool: &mut impl Tool, language: Language) {
    let count = tool.settings_tabs(language).len().max(1);
    for tab in 0..count {
        tool.show_settings(ui, tab, language);
    }
}

/// Le journal de ce dossier, avec les réglages de départ.
pub fn logger(folder: &AppFolder) -> Arc<Logger> {
    Arc::new(Logger::new(folder, &Settings::default()))
}

/// RG-40 : dans chaque thème natif, chacun de ces textes se lit sur chacun de ces fonds.
pub fn assert_readable(texts: &[Role], backgrounds: &[Role]) {
    for theme in NativeTheme::ALL {
        let colors = theme.colors();
        let find = |wanted: Role| {
            let found = colors.iter().find(|(role, _)| *role == wanted);
            found.map(|(_, rgb)| *rgb).expect("a color of the theme")
        };
        for text in texts {
            for background in backgrounds {
                let ratio = contrast(find(*text), find(*background));
                assert!(
                    ratio >= LEAST,
                    "{theme:?}: {text:?} / {background:?}: {ratio:.2}"
                );
            }
        }
    }
}
