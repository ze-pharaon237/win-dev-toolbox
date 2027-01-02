//! La liste des outils. RG-18 : un outil tient dans son dossier, ici, et n'est cité que dans `all` et `COLORS`.
//! RG-19 : sa logique va dans son dossier `domain/`, sans egui, et son affichage dans `ui/`. RG-20 : il n'utilise aucun autre outil.

use std::sync::Arc;

use eframe::egui;

use crate::{
    core::{
        i18n::{ColorTexts, Language},
        kept_data::KeptData,
        kept_files::KeptFiles,
        logger::Logger,
        notifications::News,
        themes::{ColorGroup, ToolColors},
        tool_settings::InvalidSettings,
    },
    system::folder::AppFolder,
};

pub mod ansible_vault;
pub mod jwt;
pub mod notepad;
pub mod trivy;

/// Ce que l'appli demande à un outil. Ses textes sont dans son dossier, dans les deux langues.
pub trait Tool {
    /// Une icône du jeu Phosphor, par exemple `egui_phosphor::regular::KEY`.
    fn icon(&self) -> &'static str;
    fn name(&self, language: Language) -> &str;
    /// Une phrase courte, affichée sur l'accueil.
    fn description(&self, language: Language) -> &str;
    fn ui(&mut self, ui: &mut egui::Ui, language: Language);
    /// Autour de l'outil, en points.
    fn page_margin(&self) -> i8 {
        crate::ui::style::PAGE_MARGIN
    }
    /// Appelé avant chaque image de l'outil affiché, et aussi quand la fenêtre est réduite.
    fn tick(&mut self, _ctx: &egui::Context) {}
    /// Appelé quand une autre page remplace l'outil à l'écran.
    fn hidden(&mut self, _ctx: &egui::Context) {}

    /// F-12 : appelé avant chaque image, outil affiché ou non, et aussi quand la fenêtre est réduite.
    /// Rend ce qui vient de se terminer, une seule fois. RG-35 : jamais une annulation.
    fn follow(&mut self, _ctx: &egui::Context) -> Option<News> {
        None
    }
    /// RG-33 : un traitement est en cours, à signaler sur l'onglet.
    fn is_working(&self) -> bool {
        false
    }

    /// RG-625 : ce que l'outil garde en mémoire et peut perdre sans risque. Appelé à chaque image du panneau
    /// « Mémoire », et seulement s'il est ouvert (RG-624).
    fn kept_data(&self, _language: Language) -> Vec<KeptData> {
        Vec::new()
    }
    /// RG-622, RG-623 : vide la donnée de ce nom, sans toucher à aucun texte.
    fn forget(&mut self, _key: &'static str) {}

    /// ADR 0014 : le nom de sa section dans `settings.toml`. `None` : l'outil n'a pas de réglage.
    fn settings_name(&self) -> Option<&'static str> {
        None
    }
    /// Faux si sa section ne contient que des choix faits dans l'outil, comme la taille des blocs :
    /// il n'a alors pas de groupe dans la page Réglages.
    fn has_settings_group(&self) -> bool {
        self.settings_name().is_some()
    }
    /// Une valeur absente prend sa valeur par défaut.
    fn load_settings(&mut self, _values: &toml::Value) -> Result<(), InvalidSettings> {
        Ok(())
    }
    /// RG-753 : revient aux valeurs de départ, que `changed_settings` rend ensuite. RG-754 : sans rien faire
    /// supprimer.
    fn reset_settings(&mut self) {}
    /// RG-705 : les noms de ses onglets dans la page Réglages. La page ajoute « Couleurs » (RG-707). Vide :
    /// un seul onglet.
    fn settings_tabs(&self, _language: Language) -> Vec<&'static str> {
        Vec::new()
    }
    /// Les réglages d'un de ses onglets, désigné par sa place dans `settings_tabs`.
    fn show_settings(&mut self, _ui: &mut egui::Ui, _tab: usize, _language: Language) {}
    /// RG-603 : les couleurs du thème qui n'appartiennent qu'à lui.
    fn theme_colors(&self, _language: Language) -> Option<&'static ColorTexts> {
        None
    }
    /// RG-741 : les mêmes, rangées par sujet.
    fn color_groups(&self, _language: Language) -> Vec<ColorGroup> {
        Vec::new()
    }
    /// Sa section, si elle a changé depuis le dernier appel.
    fn changed_settings(&mut self) -> Option<toml::Value> {
        None
    }

    /// RG-767 : enregistre maintenant ce qui est à garder, sans rien fermer ni demander. Rend faux en cas
    /// d'échec.
    fn save_all(&mut self, _ctx: &egui::Context) -> bool {
        true
    }
    /// F-101, F-102 : ce qu'il sait de ses fichiers. `None` : ils se copient tels quels.
    fn kept_files(&self) -> Option<Arc<dyn KeptFiles>> {
        None
    }

    /// ADR 0015 : ce qu'il faut me demander avant de fermer l'appli.
    fn closing(&mut self, _language: Language) -> Closing {
        Closing::default()
    }
    /// RG-457 : ma réponse pour ce que `closing` a donné dans `unsaved`. Elle ne s'applique que dans `close`.
    fn answer_unsaved(&mut self, _saves: bool) {}
    /// Enregistre et range avant la fermeture. `answer` est vide si rien n'a été demandé.
    /// RG-161 : rend faux si un contenu à garder n'est pas en sûreté.
    fn close(&mut self, _ctx: &egui::Context, _answer: Option<Answer>) -> bool {
        true
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Closing {
    /// RG-102 : du contenu à garder ou non.
    pub asks: bool,
    /// RG-06 : ce qui sera perdu dans tous les cas.
    pub warning: Option<String>,
    /// RG-457 : le nom de ce qui attend que je l'enregistre.
    pub unsaved: Vec<String>,
}

/// Ma réponse à la question de RG-102.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Answer {
    pub keeps: bool,
    /// RG-103 : « Ne plus demander ».
    pub is_remembered: bool,
}

/// RG-627 : les couleurs de chaque outil, dans l'ordre des onglets.
pub const COLORS: [ToolColors; 4] = [
    jwt::themes::COLORS,
    ansible_vault::themes::COLORS,
    trivy::themes::COLORS,
    notepad::themes::COLORS,
];

/// Les outils, dans l'ordre des onglets.
pub fn all(logger: &Arc<Logger>, folder: &AppFolder) -> Vec<Box<dyn Tool>> {
    let root = folder.writable_root();
    vec![
        Box::new(jwt::JwtTool::new(Arc::clone(logger), root)),
        Box::new(ansible_vault::VaultTool::new(Arc::clone(logger), root)),
        Box::new(trivy::TrivyTool::new(Arc::clone(logger), root)),
        Box::new(notepad::NotepadTool::new(Arc::clone(logger), root)),
    ]
}
