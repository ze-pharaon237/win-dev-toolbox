//! L'outil Bloc-notes (docs/cadrage/05-bloc-notes.md) : écrire vite, mettre en forme et retrouver.
//! Livraison 1 : une seule note (ADR 0037).
//! La logique est dans `domain/`, sans egui (RG-19), et l'affichage dans `ui/`.

use std::{
    path::Path,
    sync::{
        Arc,
        mpsc::{self, Receiver, Sender},
    },
    time::Duration,
};

use eframe::egui::{Context, Ui};

use self::{
    domain::{
        copied_text::CopiedText,
        editing::Editing,
        keeping::{Failure, Keeping},
        note_files::{NoteFiles, NoteId, ReadProblem, Stamp},
        settings::NotepadSettings,
    },
    texts::Texts,
    ui::{note_editor::NoteEditor, saving::DiskEnd},
};
use super::{Answer, Closing, InvalidSettings, Tool};
use crate::core::{i18n::Language, logger::Logger, notifications::News, worker::Worker};

mod domain;
mod texts;
mod ui;

#[cfg(test)]
#[path = "notepad_test.rs"]
mod notepad_test;

/// Son nom dans le journal et dans `settings.toml`.
const NAME: &str = "notepad";
/// RG-43 : un traitement plus court n'est pas noté au journal.
const SLOW: Duration = Duration::from_secs(1);

/// Ce que le thread a terminé, et en combien de temps.
type TimedEnd = (DiskEnd, Duration);

/// La note affichée.
struct OpenNote {
    id: NoteId,
    name: String,
    editing: Editing,
    editor: NoteEditor,
    /// RG-358 : son fichier, tel que l'appli le connaît. Vide tant qu'il n'existe pas.
    stamp: Option<Stamp>,
    keeping: Keeping,
    /// La dernière modification vue par `keeping`.
    seen_revision: u64,
    /// RG-359
    problem: Option<ReadProblem>,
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
    /// Vide tant qu'elle n'est pas lue.
    note: Option<OpenNote>,
    /// Le nom d'une première note, dans la langue de l'interface.
    first_name: String,
    was_shown: bool,
    copied: CopiedText,
    /// RG-357 : j'ai été prévenu que la note sera perdue.
    is_loss_announced: bool,
    settings: NotepadSettings,
    /// Les réglages tels que l'appli les connaît.
    known_settings: NotepadSettings,
}

impl NotepadTool {
    /// `root` est vide si le dossier de l'appli n'est pas modifiable (RG-41).
    pub fn new(logger: Arc<Logger>, root: Option<&Path>) -> Self {
        Self::with(logger, root, Arc::new(|| {}))
    }

    fn with(logger: Arc<Logger>, root: Option<&Path>, pause: Arc<dyn Fn() + Send + Sync>) -> Self {
        Self {
            worker: Worker::new(|(), _: &_| Ok(())),
            pause,
            ends: mpsc::channel(),
            logger,
            files: root.map(NoteFiles::new),
            note: None,
            first_name: String::new(),
            was_shown: false,
            copied: CopiedText::default(),
            is_loss_announced: false,
            settings: NotepadSettings::default(),
            known_settings: NotepadSettings::default(),
        }
    }

    /// RG-357 : la raison qui ferait perdre un texte à la fermeture.
    fn loss(&self) -> Option<Failure> {
        let note = self.note.as_ref()?;
        let failure = note.keeping.failure()?;
        // Un texte tapé puis effacé, jamais enregistré : rien à perdre.
        (note.stamp.is_some() || !note.editing.text().is_empty()).then_some(failure)
    }
}

impl Tool for NotepadTool {
    fn icon(&self) -> &'static str {
        egui_phosphor::regular::NOTE_PENCIL
    }

    fn name(&self, language: Language) -> &str {
        &Texts::of(language).name
    }

    fn description(&self, language: Language) -> &str {
        &Texts::of(language).description
    }

    fn ui(&mut self, ui: &mut Ui, language: Language) {
        let texts = Texts::of(language);
        self.open_once(ui.ctx(), texts);
        let actions = self.show(ui, texts);
        for action in actions {
            self.act(ui, action);
        }
    }

    /// RG-356 : aussi quand une autre page est affichée, ou la fenêtre réduite.
    fn follow(&mut self, ctx: &Context) -> Option<News> {
        self.follow_disk(ctx);
        None
    }

    fn hidden(&mut self, ctx: &Context) {
        self.save_now(ctx);
    }

    fn settings_name(&self) -> Option<&'static str> {
        Some(NAME)
    }

    /// RG-388 : seulement les derniers choix faits dans l'outil. Ses vrais réglages viennent en
    /// livraison 4.
    fn has_settings_group(&self) -> bool {
        false
    }

    fn load_settings(&mut self, values: &toml::Value) -> Result<(), InvalidSettings> {
        let settings: NotepadSettings = values.clone().try_into().map_err(|_| InvalidSettings)?;
        self.known_settings = settings.clone();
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

    /// RG-354 : aucune question, la note est toujours gardée. RG-357 : sauf si elle n'a pas pu l'être.
    fn closing(&mut self, language: Language) -> Closing {
        let loss = self.loss();
        self.is_loss_announced = loss.is_some();
        let texts = Texts::of(language);
        Closing {
            asks: false,
            warning: loss.map(|failure| texts.closing(failure)),
        }
    }

    fn close(&mut self, ctx: &Context, _answer: Option<Answer>) -> bool {
        self.save_before_closing(ctx) || self.loss().is_none() || self.is_loss_announced
    }
}
