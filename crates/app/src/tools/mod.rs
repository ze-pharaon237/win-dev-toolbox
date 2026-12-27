//! La liste des outils. RG-18 : un outil tient dans son dossier, ici, et n'est cité que dans `all`.
//! RG-19 : sa logique va dans un fichier à part, sans egui. RG-20 : il n'utilise aucun autre outil.

use eframe::egui;

use crate::i18n::Language;

/// Ce que l'appli demande à un outil. Ses textes sont dans son dossier, dans les deux langues.
pub trait Tool {
    /// Une icône du jeu Phosphor, par exemple `egui_phosphor::regular::KEY`.
    fn icon(&self) -> &'static str;
    fn name(&self, language: Language) -> &str;
    /// Une phrase courte, affichée sur l'accueil.
    fn description(&self, language: Language) -> &str;
    fn ui(&mut self, ui: &mut egui::Ui, language: Language);
}

/// Les outils, dans l'ordre des onglets. Vide jusqu'à l'outil d'exemple (F-02, livraison 4).
pub fn all() -> Vec<Box<dyn Tool>> {
    Vec::new()
}
