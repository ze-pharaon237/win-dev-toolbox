//! « Exporter » : quoi, dans quel format, puis où (F-74, RG-366 à RG-368).

use std::{
    path::{Path, PathBuf},
    sync::{
        Arc,
        mpsc::{self, Receiver},
    },
    thread,
};

use eframe::egui::{Context, Ui};

use crate::ui::components::buttons::radio_button;
use crate::{
    core::logger::Event,
    system::{file_dialog, safe_file},
    tools::notepad::{
        NAME, NotepadTool, OpenNote, View,
        domain::{
            export::{self, ExportFormat},
            markdown::source::Source,
            notes::{
                note_files::{Access, NoteFiles},
                note_index::NoteId,
            },
            text::note_text::Lines,
        },
        texts::Texts,
    },
    ui::components::{dialogs::dialog, messages::message},
};

/// Ce que la fenêtre de Windows doit proposer.
pub struct NewFile {
    /// Le nom de la liste de fichiers.
    pub filter: String,
    pub extension: &'static str,
    pub proposed: String,
}

impl NewFile {
    /// Ouvre la fenêtre de Windows, et attend mon choix.
    pub fn pick(&self) -> Option<PathBuf> {
        file_dialog::pick_new_file(&self.filter, self.extension, &self.proposed)
    }
}

/// Ce qui est à exporter.
enum Content {
    Lines(Lines),
    /// RG-468 : lu dans le thread de l'export. Une erreur y reste du texte.
    Source(Source),
}

impl Content {
    fn read(&self) -> Lines {
        match self {
            Self::Lines(lines) => lines.clone(),
            Self::Source(source) => source.read().0,
        }
    }
}

/// Ce que je règle avant de choisir l'emplacement.
pub struct Export {
    id: NoteId,
    name: String,
    /// Rien si la note n'est pas en mémoire : elle sera lue sur le disque.
    note: Option<Content>,
    selection: Option<Content>,
    takes_selection: bool,
    format: ExportFormat,
    /// RG-532
    is_encrypted: bool,
    /// RG-527
    access: Access,
}

pub enum Exported {
    /// Avec le nom du fichier écrit.
    Done(String),
    /// Rien n'est resté sur le disque (RG-368).
    Failed,
}

/// Ouvre la fenêtre de choix, et attend.
type Pick = dyn Fn(&NewFile) -> Option<PathBuf> + Send + Sync;

/// Où en est l'export, de la question au fichier écrit.
pub struct Exports {
    /// RG-366 : ouvre la fenêtre de Windows. Un test la remplace.
    pub pick: Arc<Pick>,
    pub asked: Option<Export>,
    /// Rien n'est reçu si j'ai fermé la fenêtre de Windows.
    pub writing: Option<Receiver<Option<Exported>>>,
    /// Le nom du fichier qui vient d'être écrit.
    pub written: Option<String>,
    pub has_failed: bool,
}

impl Default for Exports {
    fn default() -> Self {
        Self {
            pick: Arc::new(NewFile::pick),
            asked: None,
            writing: None,
            written: None,
            has_failed: false,
        }
    }
}

impl Export {
    pub(in crate::tools::notepad::ui) fn is_of(&self, id: NoteId) -> bool {
        self.id == id
    }

    /// Ce qui est écrit, dans le thread de l'export.
    fn write(&self, file: &Path, files: Option<&NoteFiles>) -> Exported {
        let chosen = if self.takes_selection {
            &self.selection
        } else {
            &self.note
        };
        let lines = chosen.as_ref().map(Content::read);
        let lines = lines.or_else(|| Some(files?.read_copy(self.id, self.access).ok()?.lines));
        let Some(lines) = lines else {
            return Exported::Failed;
        };
        let text = export::write(&self.name, &lines, self.format);
        let name = file.file_name().unwrap_or_default().to_string_lossy();
        match safe_file::export(file, text.as_bytes()) {
            Ok(()) => Exported::Done(name.into_owned()),
            Err(_) => Exported::Failed,
        }
    }
}

impl OpenNote {
    fn content_to_export(&self) -> Content {
        match &self.view {
            View::Source(view) => Content::Source(view.source()),
            _ => Content::Lines(self.as_note(self.editing.text().lines().clone())),
        }
    }

    fn selection_to_export(&self) -> Option<Content> {
        if let View::Source(view) = &self.view {
            return view.selection().map(Content::Source);
        }
        let is_empty = self.editing.selection().is_empty();
        let lines = || self.as_note(self.editing.selected_lines());
        (!is_empty).then(|| Content::Lines(lines()))
    }
}

impl NotepadTool {
    /// La sélection n'est proposée que pour la note affichée.
    pub(in crate::tools::notepad::ui) fn ask_to_export(&mut self, id: NoteId, access: Access) {
        let Some(list) = &self.list else { return };
        let name = list.name(id).to_owned();
        let is_encrypted = list.protection(id).is_encrypted();
        let shown = self.note.as_ref().filter(|note| note.id == id);
        let selection = shown.and_then(OpenNote::selection_to_export);
        let note = self.loaded().find(|note| note.id == id);
        self.exports.asked = Some(Export {
            id,
            name,
            note: note.map(OpenNote::content_to_export),
            selection,
            takes_selection: false,
            format: ExportFormat::default(),
            is_encrypted,
            access,
        });
    }

    pub(in crate::tools::notepad) fn show_export(&mut self, ui: &Ui, texts: &Texts) {
        let Some(mut export) = self.exports.asked.take() else {
            return;
        };
        let title = texts.export_title(&export.name);
        let buttons = [
            (true, &*texts.choose_place),
            (false, &*texts.common().cancel),
        ];
        let answer = dialog::show(ui.ctx(), &title, buttons, false, |ui| {
            show_choices(ui, texts, &mut export);
        });
        let Some(is_confirmed) = answer else {
            self.exports.asked = Some(export);
            return;
        };
        if let Some(note) = &mut self.note {
            note.take_focus();
        }
        if is_confirmed {
            self.start_export(ui.ctx(), texts, export);
        }
    }

    /// RG-07, RG-360 : la fenêtre de Windows attend mon choix dans son propre thread, qui écrit ensuite.
    fn start_export(&mut self, ctx: &Context, texts: &Texts, export: Export) {
        // Une fenêtre de Windows est déjà ouverte.
        if self.exports.writing.is_some() {
            return;
        }
        self.exports.has_failed = false;
        let extension = export.format.extension();
        let wanted = NewFile {
            filter: texts.format_name(export.format).to_owned(),
            extension,
            proposed: format!("{}.{extension}", file_dialog::allowed_name(&export.name)),
        };
        let (sender, receiver) = mpsc::channel();
        self.exports.writing = Some(receiver);
        let (pick, pause) = (Arc::clone(&self.exports.pick), Arc::clone(&self.pause));
        let files = self.files.clone();
        let ctx = ctx.clone();
        thread::spawn(move || {
            let file = pick(&wanted);
            let end = file.map(|file| {
                pause();
                export.write(&file, files.as_ref())
            });
            // Si l'appli s'est fermée entre-temps, personne n'attend plus la réponse.
            let _ = sender.send(end);
            ctx.request_repaint();
        });
    }

    pub(in crate::tools::notepad) fn follow_export(&mut self) {
        let Some(exporting) = &self.exports.writing else {
            return;
        };
        let end = match exporting.try_recv() {
            Err(mpsc::TryRecvError::Empty) => return,
            Err(mpsc::TryRecvError::Disconnected) => Some(Exported::Failed),
            Ok(end) => end,
        };
        self.exports.writing = None;
        match end {
            Some(Exported::Done(name)) => self.exports.written = Some(name),
            Some(Exported::Failed) => {
                self.exports.has_failed = true;
                self.logger.write(Event::ContentNotSaved { tool: NAME });
            }
            None => {}
        }
    }
}

fn show_choices(ui: &mut Ui, texts: &Texts, export: &mut Export) {
    if export.is_encrypted {
        message::warning(ui, &texts.export_is_clear);
        ui.add_space(8.0);
    }
    if export.selection.is_some() {
        ui.horizontal(|ui| {
            for (value, name) in [(false, &texts.whole_note), (true, &texts.selection)] {
                radio_button::value(ui, &mut export.takes_selection, value, name);
            }
        });
        ui.add_space(8.0);
    }
    for format in ExportFormat::ALL {
        radio_button::value(ui, &mut export.format, format, texts.format_name(format));
        // RG-366 : ce que le format perd.
        ui.indent(format.extension(), |ui| {
            ui.weak(texts.format_help(format));
        });
    }
}
