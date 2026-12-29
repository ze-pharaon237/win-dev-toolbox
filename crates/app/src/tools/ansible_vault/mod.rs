//! L'outil Ansible Vault (docs/cadrage/03-ansible-vault.md) : lire, créer et modifier un vault.
//! La logique est dans `domain/`, sans egui (RG-19), et l'affichage dans `ui/`.

use std::{sync::Arc, time::Duration};

use eframe::egui::{Context, Ui};

use self::{
    domain::{
        linked::{self, Known, Report, Request, Secret, State},
        settings::VaultSettings,
        shape::Form,
    },
    texts::Texts,
    ui::{calculation::Interruption, page},
};
use super::{Closing, InvalidSettings, Tool};
use crate::{
    core::{i18n::Language, logger::Logger, worker::Worker},
    system::clipboard,
    ui::components::{splitter::Splitter, text_field::TextField},
};

mod domain;
mod texts;
mod ui;

#[cfg(test)]
#[path = "ansible_vault_test.rs"]
mod ansible_vault_test;

/// Son nom dans le journal et dans `settings.toml`.
const NAME: &str = "ansible_vault";
/// RG-146 : avant ce délai, un calcul ne se voit pas. RG-43 : ni ne se note au journal.
const SLOW: Duration = Duration::from_secs(1);
/// La fenêtre se réveille juste après l'heure prévue, jamais juste avant.
const MARGIN: Duration = Duration::from_millis(20);

type Calculator = Worker<Request, Report>;
/// RG-198 : rend faux si la copie a échoué.
type PrivateCopy = Box<dyn Fn(&str) -> bool>;

/// RG-196 : aucun de ces champs n'est écrit sur le disque, sauf `settings`.
pub struct VaultTool {
    worker: Calculator,
    logger: Arc<Logger>,
    copy_private: PrivateCopy,
    encrypted: TextField,
    password: TextField,
    clear: TextField,
    /// RG-195 : masqué tant que je ne demande pas à le voir.
    is_password_shown: bool,
    /// RG-193
    label: TextField,
    /// RG-192
    name: TextField,
    form: Form,
    /// RG-188 : les fins de ligne de « Clair » sont celles de Windows. Le champ, lui, n'a que des `\n`.
    is_crlf: bool,
    /// Le résultat du dernier calcul terminé.
    state: State,
    known: Known,
    /// « Chiffré » vient de moi et n'est pas encore lu, ou n'est pas lisible : le reste le suit. Sinon,
    /// c'est lui qui suit le reste.
    must_read: bool,
    /// RG-183 : « Copier » attend la fin du calcul.
    copies_when_ready: bool,
    /// RG-199 : le contenu et le mot de passe du vault lu, puis de sa dernière copie.
    saved: Option<Arc<Secret>>,
    /// RG-176 : l'heure du prochain calcul, si une saisie vient d'avoir lieu.
    due: Option<f64>,
    interruption: Option<Interruption>,
    /// RG-147 : un calcul abandonné en quittant l'outil, à refaire au retour.
    is_abandoned: bool,
    /// RG-218 : la dernière copie d'un secret est ordinaire, faute de mieux.
    is_copy_ordinary: bool,
    columns: Splitter,
    settings: VaultSettings,
    /// Les réglages tels que l'appli les connaît.
    known_settings: VaultSettings,
}

impl VaultTool {
    pub fn new(logger: Arc<Logger>) -> Self {
        let worker = Worker::new(linked::run);
        Self::with(logger, worker, Box::new(clipboard::copy_private))
    }

    fn with(logger: Arc<Logger>, worker: Calculator, copy_private: PrivateCopy) -> Self {
        let settings = VaultSettings::default();
        Self {
            worker,
            logger,
            copy_private,
            encrypted: TextField::default(),
            password: TextField::default(),
            clear: TextField::default(),
            is_password_shown: false,
            label: TextField::default(),
            name: TextField::default(),
            form: Form::default(),
            is_crlf: false,
            state: State::default(),
            known: Known::default(),
            must_read: false,
            copies_when_ready: false,
            saved: None,
            due: None,
            interruption: None,
            is_abandoned: false,
            is_copy_ordinary: false,
            columns: page::columns(&settings.sizes),
            known_settings: settings.clone(),
            settings,
        }
    }

    /// RG-198, RG-218
    fn copy_secret(&mut self, ui: &Ui, text: String) {
        self.is_copy_ordinary = !(self.copy_private)(&text);
        if self.is_copy_ordinary {
            ui.copy_text(text);
        }
    }
}

impl Tool for VaultTool {
    fn icon(&self) -> &'static str {
        egui_phosphor::regular::VAULT
    }

    fn name(&self, language: Language) -> &str {
        &Texts::of(language).name
    }

    fn description(&self, language: Language) -> &str {
        &Texts::of(language).description
    }

    fn ui(&mut self, ui: &mut Ui, language: Language) {
        self.follow_worker(ui);
        let actions = self.show(ui, Texts::of(language));
        for action in actions {
            self.act(ui, action);
        }
        self.calculate_in_time(ui);
        self.keep_sizes(ui);
    }

    /// RG-147, RG-197 : le calcul est abandonné, et les champs restent.
    fn hidden(&mut self, _ctx: &Context) {
        if self.is_waiting() {
            self.worker.cancel();
            self.due = None;
            self.copies_when_ready = false;
            self.is_abandoned = true;
        }
    }

    fn settings_name(&self) -> Option<&'static str> {
        Some(NAME)
    }

    /// L'outil n'a pas de réglage : sa section ne garde que la taille des blocs.
    fn has_settings_group(&self) -> bool {
        false
    }

    fn load_settings(&mut self, values: &toml::Value) -> Result<(), InvalidSettings> {
        let settings: VaultSettings = values.clone().try_into().map_err(|_| InvalidSettings)?;
        self.known_settings = settings.clone();
        self.columns = page::columns(&settings.sizes);
        self.settings = settings;
        Ok(())
    }

    fn changed_settings(&mut self) -> Option<toml::Value> {
        if self.settings == self.known_settings {
            return None;
        }
        self.known_settings = self.settings.clone();
        toml::Value::try_from(&self.settings).ok()
    }

    /// RG-199 : rien n'est à garder (RG-196), mais un changement peut être perdu.
    fn closing(&mut self, language: Language) -> Closing {
        Closing {
            asks: false,
            warning: self
                .has_uncopied_change()
                .then(|| Texts::of(language).unsaved.clone()),
        }
    }
}
