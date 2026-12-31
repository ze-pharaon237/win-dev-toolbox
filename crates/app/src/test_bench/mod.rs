//! Ce que les tests de toute l'appli partagent (fix-0008). Compilé seulement pour les tests, et ne
//! connaît aucun outil.

use std::sync::Arc;

use crate::{
    core::{logger::Logger, settings::Settings},
    system::folder::AppFolder,
};

pub use self::{
    dropped_file::FakeDrop,
    random::{PIECES, Random},
    test_folder::TestFolder,
    tool_window::{Drawn, ToolWindow, WindowBuilder},
};

mod dropped_file;
mod random;
mod test_folder;
mod tool_window;

/// Le journal de ce dossier, avec les réglages de départ.
pub fn logger(folder: &AppFolder) -> Arc<Logger> {
    Arc::new(Logger::new(folder, &Settings::default()))
}
