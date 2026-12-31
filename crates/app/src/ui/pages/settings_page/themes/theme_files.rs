//! Importer et exporter un thème (RG-600, RG-612). La fenêtre de Windows attend mon choix : elle a son propre
//! thread (RG-07), qui lit ou écrit ensuite le fichier.

use std::{
    path::PathBuf,
    sync::mpsc::{self, Receiver, TryRecvError},
    thread,
};

use eframe::egui::Context;

use super::{ThemeDialog, ThemeEditing};
use crate::{
    core::{
        i18n::ThemeTexts,
        theme_import::{self, ImportProblem, ImportedTheme},
        themes::{self, SCHEMA},
    },
    system::safe_file,
    ui::components::messages::brief_message::BriefMessage,
};

enum FileEnd {
    /// J'ai fermé la fenêtre de Windows sans choisir.
    Cancelled,
    Imported(Result<ImportedTheme, ImportProblem>),
    /// Le nom du fichier choisi.
    Exported(String),
    NotExported,
}

/// Ce qui n'a pas marché, affiché sous la liste jusqu'à l'action suivante.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileProblem {
    Import(ImportProblem),
    NotExported,
    NotDeleted,
}

#[derive(Default)]
pub struct ThemeFiles {
    working: Option<Receiver<FileEnd>>,
    pub problem: Option<FileProblem>,
    /// RG-600 : l'export a réussi. Il s'efface tout seul.
    message: Option<BriefMessage>,
}

impl ThemeFiles {
    /// Une seule fenêtre de Windows à la fois.
    pub fn is_working(&self) -> bool {
        self.working.is_some()
    }

    pub fn show_message(&mut self, ctx: &Context) {
        self.message.take_if(|message| !message.show(ctx));
    }

    fn start(&mut self, ctx: &Context, work: impl FnOnce() -> FileEnd + Send + 'static) {
        if self.is_working() {
            return;
        }
        self.problem = None;
        let (sender, receiver) = mpsc::channel();
        self.working = Some(receiver);
        let ctx = ctx.clone();
        thread::spawn(move || {
            // Si l'appli s'est fermée entre-temps, personne n'attend plus la réponse.
            let _ = sender.send(work());
            ctx.request_repaint();
        });
    }
}

impl ThemeEditing {
    /// RG-612. `pick` attend mon choix.
    pub fn start_import(
        &mut self,
        ctx: &Context,
        pick: impl FnOnce() -> Option<PathBuf> + Send + 'static,
    ) {
        self.files.start(ctx, move || {
            let Some(file) = pick() else {
                return FileEnd::Cancelled;
            };
            FileEnd::Imported(match themes::read_file(&file) {
                Ok(Some(text)) => theme_import::read(&text),
                Ok(None) => Err(ImportProblem::TooBig),
                Err(_) => Err(ImportProblem::Unreadable),
            })
        });
    }

    /// RG-600. `content` : le fichier à écrire.
    pub fn start_export(
        &mut self,
        ctx: &Context,
        content: String,
        pick: impl FnOnce() -> Option<PathBuf> + Send + 'static,
    ) {
        self.files.start(ctx, move || {
            let Some(file) = pick() else {
                return FileEnd::Cancelled;
            };
            match safe_file::export(&file, content.as_bytes()) {
                Ok(()) => {
                    let name = file.file_name().unwrap_or_default();
                    FileEnd::Exported(name.to_string_lossy().into_owned())
                }
                Err(_) => FileEnd::NotExported,
            }
        });
    }

    /// La réponse du thread, quand elle arrive.
    pub fn follow_files(&mut self, ctx: &Context, texts: &ThemeTexts) {
        let Some(working) = &self.files.working else {
            return;
        };
        let end = match working.try_recv() {
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => FileEnd::Cancelled,
            Ok(end) => end,
        };
        self.files.working = None;
        match end {
            FileEnd::Imported(Ok(theme)) => {
                let name = theme.name.clone();
                self.dialog = Some(ThemeDialog::Import { theme, name });
            }
            FileEnd::Imported(Err(problem)) => {
                self.files.problem = Some(FileProblem::Import(problem));
            }
            FileEnd::Exported(name) => {
                let text = texts.exported.replace("{name}", &name);
                self.files.message = Some(BriefMessage::new(ctx, &text));
            }
            FileEnd::NotExported => self.files.problem = Some(FileProblem::NotExported),
            FileEnd::Cancelled => {}
        }
    }
}

impl FileProblem {
    /// RG-613 : une ligne ou une clé attendue, jamais le contenu du fichier.
    pub fn text(&self, texts: &ThemeTexts) -> String {
        let problem = match self {
            Self::Import(problem) => problem,
            Self::NotExported => return texts.not_exported.clone(),
            Self::NotDeleted => return texts.not_deleted.clone(),
        };
        let at = |text: &str, line: &usize| text.replace("{line}", &line.to_string());
        let versions = |text: &str, found: &i64| {
            let text = text.replace("{found}", &found.to_string());
            text.replace("{current}", &SCHEMA.to_string())
        };
        let problems = &texts.import_problems;
        let reason = match problem {
            ImportProblem::Unreadable => problems.unreadable.clone(),
            ImportProblem::TooBig => problems.too_big.clone(),
            ImportProblem::NotToml { line } => at(&problems.not_toml, line),
            ImportProblem::Obsolete { found } => versions(&problems.obsolete, found),
            ImportProblem::TooRecent { found } => versions(&problems.too_recent, found),
            ImportProblem::WrongValue { line } => at(&problems.wrong_value, line),
            ImportProblem::WrongColor { line } => at(&problems.wrong_color, line),
            ImportProblem::UnknownKey { line } => at(&problems.unknown_key, line),
            ImportProblem::Missing(key) => problems.missing.replace("{key}", key),
        };
        texts.not_imported.replace("{reason}", &reason)
    }
}
