//! « Ouvrir » un fichier `.md` ou `.txt` : lequel, puis une copie ou le fichier lui-même (F-78, RG-443,
//! RG-444, RG-448).

use std::{
    path::{Path, PathBuf},
    sync::{
        Arc,
        mpsc::{self, Receiver},
    },
    thread,
};

use chrono::Local;
use eframe::egui::{Context, Ui};

use super::{dropped_file::DropRefusal, loading::DiskEnd};
use crate::ui::components::buttons::radio_button;
use crate::{
    system::{file_dialog, folder, windows_identity::Method},
    tools::notepad::{
        NotepadTool,
        domain::notes::{
            note_files::{Access, ReadProblem},
            note_index::NoteId,
            note_list::{Entry, NoteList},
            outside_file::{self, EXTENSIONS, FileFormat, OutsideFile},
        },
        texts::Texts,
    },
    ui::components::dialogs::dialog,
};

/// Ouvre la fenêtre de Windows, et attend mon choix. `filter` : le nom de la liste de fichiers.
fn pick(filter: &str) -> Option<PathBuf> {
    file_dialog::pick_file(filter, &EXTENSIONS)
}

/// Le fichier choisi, avant de savoir quoi en faire.
pub struct FileToOpen {
    file: OutsideFile,
    is_on_network: bool,
    is_in_place: bool,
}

/// Ouvre la fenêtre de choix, et attend.
type Pick = dyn Fn(&str) -> Option<PathBuf> + Send + Sync;

/// Où en est l'ouverture d'un fichier, choisi ou déposé.
pub struct Opens {
    /// RG-443 : ouvre la fenêtre de Windows. Un test la remplace.
    pub pick: Arc<Pick>,
    pub picking: Option<Receiver<Option<PathBuf>>>,
    pub asked: Option<FileToOpen>,
    /// RG-448 : le fichier à importer n'a pas pu l'être.
    pub problem: Option<ReadProblem>,
    /// RG-781 : une note verrouillée. Windows doit me reconnaître avant de l'importer.
    pub locked: Option<(PathBuf, Method)>,
    /// RG-454
    pub drop_refusal: Option<DropRefusal>,
}

impl Default for Opens {
    fn default() -> Self {
        Self {
            pick: Arc::new(pick),
            picking: None,
            asked: None,
            problem: None,
            locked: None,
            drop_refusal: None,
        }
    }
}

impl NotepadTool {
    /// RG-07 : la fenêtre de Windows attend mon choix dans son propre thread.
    pub(in crate::tools::notepad::ui) fn ask_to_open(&mut self, ctx: &Context, texts: &Texts) {
        // Elle est déjà ouverte.
        if self.opens.picking.is_some() || self.files.is_none() {
            return;
        }
        let (sender, receiver) = mpsc::channel();
        self.opens.picking = Some(receiver);
        let pick = Arc::clone(&self.opens.pick);
        let filter = texts.openable_files.clone();
        let ctx = ctx.clone();
        thread::spawn(move || {
            // Si l'appli s'est fermée entre-temps, personne n'attend plus la réponse.
            let _ = sender.send(pick(&filter));
            ctx.request_repaint();
        });
    }

    pub(in crate::tools::notepad) fn follow_opening(&mut self, ctx: &Context) {
        let Some(opening) = &self.opens.picking else {
            return;
        };
        let picked = match opening.try_recv() {
            Err(mpsc::TryRecvError::Empty) => return,
            Err(mpsc::TryRecvError::Disconnected) => None,
            Ok(picked) => picked,
        };
        self.opens.picking = None;
        if let Some(path) = picked {
            self.receive_file(ctx, &path);
        }
    }

    /// Choisi dans la fenêtre de Windows, ou déposé (RG-453).
    pub(super) fn receive_file(&mut self, ctx: &Context, path: &Path) {
        if outside_file::is_note(path) {
            // RG-781 : il n'y a rien à choisir.
            return self.import(ctx, path.to_owned(), Access::Usual);
        }
        let Some(file) = OutsideFile::new(path) else {
            self.has_failed_action = true;
            return;
        };
        let known = self.list.as_ref().and_then(|list| list.outside(&file));
        match known {
            Some(id) => self.show_note(ctx, id),
            None => {
                self.opens.asked = Some(FileToOpen {
                    is_on_network: folder::is_on_network(path.parent().unwrap_or(Path::new(""))),
                    is_in_place: false,
                    file,
                });
            }
        }
    }

    pub(in crate::tools::notepad) fn show_opening(&mut self, ui: &Ui, texts: &Texts) {
        let Some(mut to_open) = self.opens.asked.take() else {
            return;
        };
        let title = texts.open_title(&to_open.file.name());
        let buttons = [(true, &*texts.open), (false, &*texts.common().cancel)];
        let is_automatic = self.settings.saves_files;
        let answer = dialog::show(ui.ctx(), &title, buttons, false, |ui| {
            show_choices(ui, texts, &mut to_open, is_automatic);
        });
        match answer {
            None => self.opens.asked = Some(to_open),
            Some(true) if to_open.is_in_place => self.open_in_place(ui.ctx(), to_open.file),
            Some(true) => self.import(ui.ctx(), to_open.file.path().to_owned(), Access::Usual),
            Some(false) => {
                if let Some(note) = &mut self.note {
                    note.take_focus();
                }
            }
        }
    }

    /// RG-444 : une nouvelle note, au nom du fichier. RG-781 : ou à celui que donne un `.ngbmd`.
    pub(in crate::tools::notepad::ui) fn import(
        &mut self,
        ctx: &Context,
        path: PathBuf,
        access: Access,
    ) {
        let Some(list) = &mut self.list else { return };
        let name = path.file_stem().unwrap_or_default().to_string_lossy();
        let id = list.create(name.into_owned(), Local::now().timestamp());
        // Avant de l'afficher : elle n'a pas de fichier à lire.
        self.reading.insert(id);
        self.queue(ctx, move |files| DiskEnd::Copied {
            id,
            result: Box::new(files.import(&path, access)),
            imported: Some(path),
        });
        self.show_note(ctx, id);
    }

    /// RG-445
    fn open_in_place(&mut self, ctx: &Context, file: OutsideFile) {
        let (Some(list), Some(files)) = (&mut self.list, &self.files) else {
            return;
        };
        let id = list.new_id();
        files.follow_outside(id, &file);
        list.add(Entry {
            id,
            name: file.name(),
            modified: Local::now().timestamp(),
            has_file: true,
            is_readable: true,
            outside: Some(file),
            ..Entry::default()
        });
        self.show_note(ctx, id);
    }

    /// RG-447 : « Retirer de la liste ». Le fichier reste où il est.
    pub(in crate::tools::notepad::ui) fn leave(&mut self, ctx: &Context, id: NoteId) {
        if !self.ask_before_closing_tab(ctx, id, true) {
            self.leave_now(ctx, id);
        }
    }

    pub(super) fn leave_now(&mut self, ctx: &Context, id: NoteId) {
        self.leaving.insert(id);
        self.close_tab_now(ctx, id);
    }

    /// Une fois enregistrée. Si elle n'a pas pu l'être, son onglet est revenu, et elle reste.
    pub(super) fn forget_left_files(&mut self) {
        let Some(list) = &mut self.list else { return };
        for id in std::mem::take(&mut self.leaving) {
            // RG-457 : sa copie de secours est peut-être en train d'être enregistrée.
            if self.others.contains_key(&id) || list.has_backup(id) {
                if !list.has_tab(id) {
                    self.leaving.insert(id);
                }
            } else if !list.has_tab(id) {
                list.take(id);
                if let Some(files) = &self.files {
                    files.forget_outside(id);
                }
                self.is_index_touched = true;
            }
        }
    }

    pub(in crate::tools::notepad::ui) fn format_of(&self, id: NoteId) -> Option<FileFormat> {
        self.list
            .as_ref()
            .and_then(|list| NoteList::format(list, id))
    }
}

/// `is_automatic` : le fichier s'enregistrera tout seul (RG-450).
fn show_choices(ui: &mut Ui, texts: &Texts, to_open: &mut FileToOpen, is_automatic: bool) {
    let help = if to_open.is_on_network {
        &texts.open_in_place_on_network
    } else {
        &texts.open_in_place_help(to_open.file.format, is_automatic)
    };
    for (value, is_enabled, name, help) in [
        (false, true, &texts.import_copy, &texts.import_copy_help),
        (true, !to_open.is_on_network, &texts.open_in_place, help),
    ] {
        ui.add_enabled_ui(is_enabled, |ui| {
            radio_button::value(ui, &mut to_open.is_in_place, value, name);
        });
        ui.indent(value, |ui| ui.weak(help));
    }
}
