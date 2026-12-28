//! La liste des outils. RG-18 : un outil tient dans son dossier, ici, et n'est cité que dans `all`.
//! RG-19 : sa logique va dans son dossier `domain/`, sans egui, et son affichage dans `ui/`. RG-20 : il n'utilise aucun autre outil.

use std::sync::Arc;

use eframe::egui;

use crate::core::{i18n::Language, logger::Logger};

pub mod jwt;

/// Ce que l'appli demande à un outil. Ses textes sont dans son dossier, dans les deux langues.
pub trait Tool {
    /// Une icône du jeu Phosphor, par exemple `egui_phosphor::regular::KEY`.
    fn icon(&self) -> &'static str;
    fn name(&self, language: Language) -> &str;
    /// Une phrase courte, affichée sur l'accueil.
    fn description(&self, language: Language) -> &str;
    fn ui(&mut self, ui: &mut egui::Ui, language: Language);
    /// Appelé quand une autre page remplace l'outil à l'écran.
    fn hidden(&mut self) {}
}

/// Les outils, dans l'ordre des onglets.
pub fn all(logger: &Arc<Logger>) -> Vec<Box<dyn Tool>> {
    vec![Box::new(jwt::JwtTool::new(Arc::clone(logger)))]
}
