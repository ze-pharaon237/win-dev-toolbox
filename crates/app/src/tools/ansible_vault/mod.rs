//! L'outil Ansible Vault (docs/cadrage/03-ansible-vault.md) : lire, créer et modifier un vault, ou
//! toutes les valeurs d'un YAML.
//! La logique est dans `domain/`, sans egui (RG-19), et l'affichage dans `ui/`.

use std::{path::Path, sync::Arc, time::Duration};

use eframe::egui::{Context, Ui};

use super::{Answer, Closing, InvalidSettings, Tool};
use crate::{
    core::{
        i18n::{ColorTexts, Language},
        kept_data::{self, KeptData},
        kept_files::KeptFiles,
        logger::Logger,
        themes::ColorGroup,
        tool_settings::ToolSettings,
        worker::Worker,
    },
    system::clipboard,
    ui::components::{splitter::Splitter, text_field::TextField},
};
use {
    domain::{
        keeping::{
            kept_page::{KeptPage, PortablePage},
            page_cache::PageCache,
        },
        linked::{self, Known, Report, Request, Secret, State},
        settings::VaultSettings,
        vault::{progress::Progress, shape::Form},
        yaml::value_list::List,
    },
    texts::Texts,
    ui::{away::Away, calculation::Interruption, page, status_bar::label_passwords::LabelPassword},
};

mod domain;
mod texts;
pub mod themes;
mod ui;

#[cfg(test)]
#[path = "tests/ansible_vault_test.rs"]
mod ansible_vault_test;
/// Pour le parcours de toute l'appli.
#[cfg(test)]
pub use domain::yaml::value_list::value_list_test::value as value_for_tests;

/// Son nom dans le journal et dans `settings.toml`.
const NAME: &str = "ansible_vault";
/// RG-146 : avant ce délai, un calcul ne se voit pas. RG-43 : ni ne se note au journal.
const SLOW: Duration = Duration::from_secs(1);
/// La fenêtre se réveille juste après l'heure prévue, jamais juste avant.
const MARGIN: Duration = Duration::from_millis(20);

type Calculator = Worker<Request, Report>;
/// RG-198 : rend faux si la copie a échoué.
type PrivateCopy = Box<dyn Fn(&str) -> bool>;

/// RG-196 : rien n'est écrit sur le disque, sauf `settings`, un gros contenu dans le cache chiffré
/// (RG-210), et « Chiffré » si je choisis de le garder (RG-230).
pub struct VaultTool {
    worker: Calculator,
    logger: Arc<Logger>,
    copy_private: PrivateCopy,
    encrypted: TextField,
    password: TextField,
    clear: TextField,
    /// RG-195 : masqué tant que je ne demande pas à le voir.
    is_password_shown: bool,
    /// RG-549 : l'étiquette lue dans le vault. Elle se change dans « Chiffré ».
    label: String,
    /// RG-550 : la version de « Chiffré » déjà relue, et si Ansible ignore une de ses étiquettes.
    ignored_label: (u64, bool),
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
    /// F-45 : les valeurs d'un YAML. Absente, la page montre un vault seul.
    list: Option<List>,
    /// RG-228 : un champ par étiquette de la liste. Vide pour un vault seul, qui a `password`.
    label_passwords: Vec<LabelPassword>,
    /// RG-226 : la valeur ouverte sous la liste. « Clair » contient son texte.
    selected: Option<usize>,
    /// RG-215 : le YAML en clair, vide si c'est la liste qui est affichée.
    clear_yaml: TextField,
    /// RG-205 : celui du dernier calcul demandé.
    progress: Arc<Progress>,
    cache: Arc<PageCache>,
    /// RG-210 : le contenu, pendant que l'outil n'est pas affiché.
    away: Option<Away>,
    /// RG-213
    is_cache_lost: bool,
    kept: KeptPage,
    /// RG-230 : ce qui était gardé n'est relu qu'au premier affichage.
    was_shown: bool,
    columns: Splitter,
    /// RG-226 : entre la liste et la valeur ouverte.
    value_rows: Splitter,
    settings: ToolSettings<VaultSettings>,
}

impl VaultTool {
    /// `root` est vide si le dossier de l'appli n'est pas modifiable (RG-41).
    pub fn new(logger: Arc<Logger>, root: Option<&Path>) -> Self {
        let worker = Worker::new(linked::run);
        Self::with(logger, root, worker, Box::new(clipboard::copy_private))
    }

    fn with(
        logger: Arc<Logger>,
        root: Option<&Path>,
        worker: Calculator,
        copy_private: PrivateCopy,
    ) -> Self {
        let settings = ToolSettings::<VaultSettings>::default();
        Self {
            worker,
            logger,
            copy_private,
            encrypted: TextField::default(),
            password: TextField::default(),
            clear: TextField::default(),
            is_password_shown: false,
            label: String::new(),
            ignored_label: (0, false),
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
            list: None,
            label_passwords: Vec::new(),
            selected: None,
            clear_yaml: TextField::default(),
            progress: Arc::default(),
            cache: Arc::new(PageCache::new(root)),
            away: None,
            is_cache_lost: false,
            kept: KeptPage::new(root),
            was_shown: false,
            columns: page::columns(&settings.sizes),
            value_rows: page::value_rows(&settings.sizes),
            settings,
        }
    }

    fn fields(&self) -> impl Iterator<Item = &TextField> {
        let fields = [
            &self.encrypted,
            &self.password,
            &self.clear,
            &self.name,
            &self.clear_yaml,
        ];
        let passwords = self.label_passwords.iter().map(|row| &row.field);
        fields.into_iter().chain(passwords)
    }

    fn fields_mut(&mut self) -> impl Iterator<Item = &mut TextField> {
        let fields = [
            &mut self.encrypted,
            &mut self.password,
            &mut self.clear,
            &mut self.name,
            &mut self.clear_yaml,
        ];
        let passwords = self.label_passwords.iter_mut().map(|row| &mut row.field);
        fields.into_iter().chain(passwords)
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
        self.bring_back_kept_page();
        if !self.come_back(ui.ctx()) {
            ui.weak(&Texts::of(language).loading);
            return;
        }
        self.follow_worker(ui);
        let actions = self.show(ui, Texts::of(language));
        for action in actions {
            self.act(ui, action);
        }
        self.calculate_in_time(ui);
        self.keep_sizes(ui);
    }

    /// RG-147, RG-197, RG-210 : le calcul est abandonné, et le contenu reste, en mémoire ou dans le
    /// cache.
    fn hidden(&mut self, _ctx: &Context) {
        if self.is_waiting() {
            self.abandon();
        }
        self.go_away();
    }

    fn kept_data(&self, language: Language) -> Vec<KeptData> {
        let bytes = self.fields().map(TextField::undo_memory);
        vec![kept_data::undo_history(language, bytes.sum())]
    }

    fn forget(&mut self, key: &'static str) {
        if key == kept_data::UNDO_HISTORY {
            self.fields_mut().for_each(TextField::forget_undo);
        }
    }

    fn settings_name(&self) -> Option<&'static str> {
        Some(NAME)
    }

    fn load_settings(&mut self, values: &toml::Value) -> Result<(), InvalidSettings> {
        self.settings.load(values)?;
        self.columns = page::columns(&self.settings.sizes);
        self.value_rows = page::value_rows(&self.settings.sizes);
        Ok(())
    }

    fn reset_settings(&mut self) {
        *self.settings = VaultSettings::default();
        self.columns = page::columns(&self.settings.sizes);
        self.value_rows = page::value_rows(&self.settings.sizes);
        // RG-239 : un échec est repris et signalé à la fermeture.
        let _ = self.apply_password_settings();
    }

    fn show_settings(&mut self, ui: &mut Ui, _tab: usize, language: Language) {
        self.show_settings_group(ui, Texts::of(language));
    }

    fn theme_colors(&self, language: Language) -> Option<&'static ColorTexts> {
        Some(&Texts::of(language).theme_colors)
    }

    fn color_groups(&self, language: Language) -> Vec<ColorGroup> {
        themes::color_groups(Texts::of(language))
    }

    fn changed_settings(&mut self) -> Option<toml::Value> {
        self.settings.changed()
    }

    /// RG-102, RG-199, RG-230, RG-232
    fn save_all(&mut self, ctx: &Context) -> bool {
        self.keep_now(ctx)
    }

    fn kept_files(&self) -> Option<Arc<dyn KeptFiles>> {
        Some(Arc::new(PortablePage))
    }

    fn closing(&mut self, language: Language) -> Closing {
        Closing {
            asks: self.asks_to_keep(),
            warning: self
                .loses_a_change()
                .then(|| Texts::of(language).unsaved.clone()),
            ..Closing::default()
        }
    }

    /// RG-212 : le cache est supprimé, après le retour de son contenu en mémoire. Si un autre outil
    /// empêche la fermeture, rien n'est perdu.
    fn close(&mut self, ctx: &Context, answer: Option<Answer>) -> bool {
        if self.worker.waiting_for().is_some() {
            self.abandon();
        }
        self.worker.finish();
        let is_closed = self.keep_or_remove(ctx, answer);
        self.cache.remove();
        is_closed
    }
}
