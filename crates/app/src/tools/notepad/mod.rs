//! L'outil Bloc-notes (docs/cadrage/05-bloc-notes.md) : écrire vite, mettre en forme et retrouver.
//! Livraisons 1 à 4 (ADR 0037, ADR 0038, ADR 0040 à ADR 0045), puis l'enregistrement au choix
//! et le dépôt d'un fichier (ADR 0046, ADR 0047). Le code source d'une note : ADR 0048. Les notes
//! chiffrées : evol-0006 et ADR 0053.
//! La logique est dans `domain/`, sans egui (RG-19), et l'affichage dans `ui/`.

use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
    sync::{
        Arc,
        mpsc::{self, Receiver, Sender},
    },
    time::Duration,
};

use chrono::{Local, NaiveDate};
use eframe::egui::{Context, Ui};

use super::{Answer, Closing, InvalidSettings, Tool};
use crate::{
    core::{
        i18n::{ColorTexts, Language},
        kept_data::KeptData,
        kept_files::KeptFiles,
        logger::Logger,
        notifications::News,
        themes::ColorGroup,
        tool_settings::ToolSettings,
        worker::Worker,
    },
    ui::components::{messages::brief_message::BriefMessage, private_copy},
};
use {
    domain::{
        copied_text::CopiedText,
        editing::{Editing, days_order},
        markdown::source::Problem,
        notes::trash::Kept,
        notes::{
            keeping::{Failure, Keeping},
            note_files::{NoteFiles, PortableNotes, ReadProblem},
            note_index::{Index, NoteId},
            note_list::NoteList,
            outside_file::FileFormat,
        },
        settings::NotepadSettings,
        text::task_list,
    },
    texts::Texts,
    ui::{
        days_order_dialog::DaysQuestion,
        encryption::Encryption,
        files::{
            export_dialog::Exports,
            loading::{DiskEnd, Resting},
            open_dialog::Opens,
            unsaved_question::UnsavedQuestion,
        },
        link_bubble::LinkBubble,
        note_editor::NoteEditor,
        notes::{confirmation::Confirmation, notes_panel::PanelState, removing::Removing},
        search::{search_bar::SearchBar, search_everywhere::Searches},
        selected_count::SelectedCount,
        settings_group,
        shortcut_keys::ShortcutKeys,
        views::{enlarged_block::EnlargedBlock, source_view::SourceView, task_view::TaskView},
    },
};

mod domain;
mod texts;
pub mod themes;
mod ui;

#[cfg(test)]
#[path = "tests/notepad_test.rs"]
mod notepad_test;

/// Son nom dans le journal et dans `settings.toml`.
const NAME: &str = "notepad";
/// RG-43 : un traitement plus court n'est pas noté au journal.
const SLOW: Duration = Duration::from_secs(1);

/// Ce que le thread a terminé, et en combien de temps.
type TimedEnd = (DiskEnd, Duration);

/// Ce qui occupe la place de la note.
enum View {
    Note,
    /// RG-373
    Tasks(TaskView),
    /// RG-345
    Enlarged(Box<EnlargedBlock>),
    /// RG-462
    Source(Box<SourceView>),
}

/// Pourquoi un collage n'a pas donné ce qui était attendu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PasteRefusal {
    /// RG-369 : rien n'a été collé.
    TooLarge,
    /// RG-783 : collé tel quel.
    Format(Problem),
}

/// Ce que la barre compte dans la note, seulement quand elle change.
#[derive(Default)]
struct Counts {
    seen_revision: Option<u64>,
    /// RG-373 : les tâches non terminées.
    tasks_left: usize,
    /// RG-784 : les accordéons que « Ranger les jours » peut déplacer.
    days: usize,
}

impl Counts {
    fn of(&mut self, editing: &Editing) -> &Self {
        let revision = Some(editing.revision());
        if self.seen_revision != revision {
            let lines = editing.text().lines();
            *self = Self {
                seen_revision: revision,
                tasks_left: task_list::left(lines),
                days: days_order::count_days(lines),
            };
        }
        self
    }
}

/// Une note en mémoire : celle qui est affichée, ou celle d'un autre onglet.
struct OpenNote {
    id: NoteId,
    editing: Editing,
    editor: NoteEditor,
    keeping: Keeping,
    /// La dernière modification vue par `keeping`, dans la note et dans son source.
    seen_revision: [u64; 2],
    /// RG-358 : le fichier que je voulais prendre est illisible.
    problem: Option<ReadProblem>,
    view: View,
    /// RG-466 : celui que je viens de quitter, avec son historique.
    last_source: Option<Box<SourceView>>,
    counts: Counts,
    /// RG-586
    selected: SelectedCount,
    /// RG-426 : ouverte sous les boutons.
    search: Option<SearchBar>,
    /// RG-369 : la version de la note au moment du refus. Le message s'efface à la modification suivante.
    refused_paste: Option<(u64, PasteRefusal)>,
    /// RG-445 : un fichier modifié sur place.
    outside: Option<FileFormat>,
    /// RG-353 : plus il est petit, plus son dernier affichage est ancien.
    shown_at: u64,
}

/// Un message avec « Annuler », et ce qu'il annule.
enum Undo {
    /// RG-386 : la version de la note juste après la suppression.
    Accordion(u64),
    /// RG-361
    Note(NoteId),
}

pub struct NotepadTool {
    /// Il ne fait que des tâches, dans l'ordre : aucun calcul à remplacer.
    worker: Worker<(), ()>,
    /// Appelée avant chaque accès au disque. Un test s'en sert pour le ralentir (RG-360).
    pause: Arc<dyn Fn() + Send + Sync>,
    ends: (Sender<TimedEnd>, Receiver<TimedEnd>),
    logger: Arc<Logger>,
    /// RG-41 : vide si le dossier de l'appli n'est pas modifiable.
    files: Option<NoteFiles>,
    /// Vide tant que le dossier n'est pas lu.
    list: Option<NoteList>,
    /// La note affichée. Vide sans onglet, ou tant qu'elle n'est pas lue.
    note: Option<OpenNote>,
    /// Les autres notes en mémoire : celles des onglets, et celles qui ne sont pas encore enregistrées.
    others: BTreeMap<NoteId, OpenNote>,
    /// RG-420 : l'historique des notes libérées.
    resting: BTreeMap<NoteId, Resting>,
    /// Les notes demandées au thread.
    reading: BTreeSet<NoteId>,
    /// RG-417
    unreadable: BTreeMap<NoteId, ReadProblem>,
    /// RG-361 : de quoi remettre en place une note supprimée.
    removing: BTreeMap<NoteId, Removing>,
    /// RG-353 : un test remplace ainsi la limite des réglages, en octets.
    memory: Option<usize>,
    /// RG-460
    is_band_closed: bool,
    /// Compte les affichages, pour `OpenNote::shown_at`.
    showings: u64,
    /// L'index tel qu'il est sur le disque, et s'il faut le comparer.
    written_index: Index,
    is_index_touched: bool,
    panel: PanelState,
    confirmation: Option<Confirmation>,
    /// RG-457 : en fermant un onglet, puis ma réponse à la fermeture de l'appli.
    unsaved_question: Option<UnsavedQuestion>,
    saves_at_closing: Option<bool>,
    /// Le dernier changement demandé sur un fichier a échoué.
    has_failed_action: bool,
    encryption: Encryption,
    was_shown: bool,
    copied: CopiedText,
    keys: ShortcutKeys,
    /// RG-340 : le jour, demandé à chaque fois. Un test le remplace.
    today: Arc<dyn Fn() -> NaiveDate>,
    /// RG-380 : le jour encadré dans le calendrier, tant qu'il est ouvert.
    picked_day: Option<NaiveDate>,
    /// RG-784
    days_question: Option<DaysQuestion>,
    /// RG-422
    link_bubble: Option<LinkBubble>,
    searches: Searches,
    exports: Exports,
    opens: Opens,
    /// RG-566 : à annoncer dès que l'outil est affiché.
    has_renamed_files: bool,
    /// RG-447 : à retirer de la liste dès qu'ils sont enregistrés.
    leaving: BTreeSet<NoteId>,
    /// Le nombre de notes et leur taille, pour la page Réglages, et sa dernière image.
    measured: Option<(usize, u64)>,
    settings_frame: u64,
    message: Option<BriefMessage>,
    undo: Option<(BriefMessage, Undo)>,
    /// RG-357 : j'ai été prévenu que la note sera perdue.
    is_loss_announced: bool,
    settings: ToolSettings<NotepadSettings>,
}

impl NotepadTool {
    /// `root` est vide si le dossier de l'appli n'est pas modifiable (RG-41).
    pub fn new(logger: Arc<Logger>, root: Option<&Path>) -> Self {
        Self::with(logger, root, Arc::new(|| {}))
    }

    fn with(logger: Arc<Logger>, root: Option<&Path>, pause: Arc<dyn Fn() + Send + Sync>) -> Self {
        Self {
            worker: Worker::new(|(), _: &_| Ok(())),
            searches: Searches::new(&pause),
            exports: Exports::default(),
            opens: Opens::default(),
            has_renamed_files: false,
            leaving: BTreeSet::new(),
            measured: None,
            settings_frame: 0,
            link_bubble: None,
            pause,
            ends: mpsc::channel(),
            logger,
            files: root.map(NoteFiles::new),
            list: None,
            note: None,
            others: BTreeMap::new(),
            resting: BTreeMap::new(),
            reading: BTreeSet::new(),
            unreadable: BTreeMap::new(),
            removing: BTreeMap::new(),
            memory: None,
            is_band_closed: false,
            showings: 0,
            written_index: Index::default(),
            is_index_touched: false,
            panel: PanelState::default(),
            confirmation: None,
            unsaved_question: None,
            saves_at_closing: None,
            has_failed_action: false,
            encryption: Encryption::default(),
            was_shown: false,
            copied: CopiedText::default(),
            keys: ShortcutKeys::default(),
            today: Arc::new(|| Local::now().date_naive()),
            picked_day: None,
            days_question: None,
            message: None,
            undo: None,
            is_loss_announced: false,
            settings: ToolSettings::default(),
        }
    }

    /// Toutes les notes en mémoire.
    fn loaded(&self) -> impl Iterator<Item = &OpenNote> {
        self.note.iter().chain(self.others.values())
    }

    fn loaded_mut(&mut self) -> impl Iterator<Item = &mut OpenNote> {
        self.note.iter_mut().chain(self.others.values_mut())
    }

    fn loaded_note(&mut self, id: NoteId) -> Option<&mut OpenNote> {
        self.loaded_mut().find(|note| note.id == id)
    }

    /// RG-357 : les raisons qui feraient perdre un texte à la fermeture.
    fn losses(&self) -> Vec<Failure> {
        let removing = self.removing.values().filter_map(Removing::note);
        let notes = self.loaded().chain(removing);
        notes.filter_map(OpenNote::loss).collect()
    }
}

impl OpenNote {
    fn loss(&self) -> Option<Failure> {
        let failure = self.keeping.failure()?;
        // RG-457 : celle qui m'attend a sa propre question.
        let is_lost = self.is_worth_keeping() && !self.keeping.is_waiting_for_me();
        is_lost.then_some(failure)
    }
}

impl Tool for NotepadTool {
    fn icon(&self) -> &'static str {
        egui_phosphor::regular::NOTE_PENCIL
    }

    /// RG-587
    fn page_margin(&self) -> i8 {
        12
    }

    fn name(&self, language: Language) -> &str {
        &Texts::of(language).name
    }

    fn description(&self, language: Language) -> &str {
        &Texts::of(language).description
    }

    fn ui(&mut self, ui: &mut Ui, language: Language) {
        let texts = Texts::of(language);
        self.open_once(ui.ctx());
        self.follow_identity(ui.ctx(), texts);
        let (actions, copied) = private_copy::catch(ui, |ui| self.show(ui, texts));
        if let Some(text) = copied {
            self.copy(ui.ctx(), text, texts);
        }
        for action in actions {
            self.act(ui, action, texts);
        }
        self.show_messages(ui, texts);
        self.show_confirmation(ui, texts);
        self.show_method_choice(ui, texts);
        self.show_other_method(ui, texts);
        self.show_unsaved_question(ui, texts);
        self.show_export(ui, texts);
        self.show_opening(ui, texts);
        self.show_days_question(ui, texts);
    }

    /// RG-356 : aussi quand une autre page est affichée, ou la fenêtre réduite.
    fn follow(&mut self, ctx: &Context) -> Option<News> {
        self.follow_disk(ctx);
        self.follow_locks(ctx);
        self.follow_search(ctx);
        self.follow_everywhere(ctx);
        self.follow_export();
        self.follow_opening(ctx);
        None
    }

    fn hidden(&mut self, ctx: &Context) {
        self.save_now(ctx);
    }

    fn kept_data(&self, language: Language) -> Vec<KeptData> {
        self.list_kept_data(language)
    }

    fn forget(&mut self, key: &'static str) {
        self.forget_kept_data(key);
    }

    fn settings_name(&self) -> Option<&'static str> {
        Some(NAME)
    }

    fn load_settings(&mut self, values: &toml::Value) -> Result<(), InvalidSettings> {
        self.settings.load(values)
    }

    fn reset_settings(&mut self) {
        // RG-754 : une durée plus courte effacerait des notes de la corbeille.
        let trash_kept = self.settings.trash_kept.longest(Kept::default());
        *self.settings = NotepadSettings {
            trash_kept,
            ..NotepadSettings::default()
        };
    }

    fn settings_tabs(&self, language: Language) -> Vec<&'static str> {
        settings_group::tabs(Texts::of(language))
    }

    fn show_settings(&mut self, ui: &mut Ui, tab: usize, language: Language) {
        self.show_settings_group(ui, tab, Texts::of(language));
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

    /// RG-354 : aucune question, une note est toujours gardée. RG-357 : sauf si elle n'a pas pu l'être.
    /// RG-457 : ou si elle attend que je l'enregistre.
    fn save_all(&mut self, ctx: &Context) -> bool {
        self.save_all(ctx)
    }

    fn kept_files(&self) -> Option<Arc<dyn KeptFiles>> {
        Some(Arc::new(PortableNotes))
    }

    fn closing(&mut self, language: Language) -> Closing {
        let warning = Texts::of(language).closing(&self.losses());
        self.is_loss_announced = warning.is_some();
        self.saves_at_closing = None;
        let waiting = self.waiting_notes().into_iter();
        let waiting = waiting.filter(|id| self.is_question_needed(*id));
        let names = waiting.filter_map(|id| Some(self.list.as_ref()?.name(id).to_owned()));
        Closing {
            asks: false,
            warning,
            unsaved: names.collect(),
        }
    }

    fn answer_unsaved(&mut self, saves: bool) {
        self.saves_at_closing = Some(saves);
    }

    fn close(&mut self, ctx: &Context, _answer: Option<Answer>) -> bool {
        let is_saved = self.save_before_closing(ctx);
        // RG-457 : jamais sans ma réponse, ni si « Enregistrer » a échoué.
        self.waiting_notes().is_empty()
            && (is_saved || self.losses().is_empty() || self.is_loss_announced)
    }
}
