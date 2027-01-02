//! Les notes en mémoire : lire le dossier, afficher la note d'un onglet, libérer les autres (RG-350,
//! RG-353, RG-360, RG-420). Le disque se lit dans le thread de l'outil : l'interface n'attend jamais.

use std::{path::PathBuf, time::Instant};

use eframe::egui::Context;

use crate::{
    core::logger::Event,
    tools::notepad::{
        Counts, NAME, NotepadTool, OpenNote, Undo, View,
        domain::{
            editing::{Editing, history::History},
            markdown::note_format::Note,
            notes::{
                keeping::{Failure, Keeping},
                note_files::{FileState, NoteFiles, Opening, ReadProblem, Stored},
                note_index::{NoteId, Position},
                note_list::{Entry, NoteList},
                outside_file::FileFormat,
                protection::Protection,
            },
            text::note_text::{Lines, NoteText},
        },
        ui::{note_editor::NoteEditor, notes::notes_panel, selected_count::SelectedCount},
    },
};

/// Ce que le thread a terminé.
pub enum DiskEnd {
    Opened(Box<Opening>),
    Read(NoteId, Box<Result<Stored, ReadProblem>>),
    /// RG-352, RG-444 : le contenu d'une note à dupliquer ou d'un fichier importé, pour la note de ce numéro.
    Copied {
        id: NoteId,
        result: Box<Result<Note, ReadProblem>>,
        /// Le fichier importé. Rien pour une note dupliquée.
        imported: Option<PathBuf>,
    },
    Saved(NoteId, Result<FileState, Failure>),
    /// RG-458 : vrai si la copie de secours est écrite.
    BackedUp(NoteId, bool),
    BackupForgotten(NoteId),
    Renamed {
        id: NoteId,
        /// L'ancien, puis le nouveau.
        names: [String; 2],
        /// Rien si elle n'a que sa copie de secours.
        result: Result<Option<FileState>, Failure>,
    },
    /// RG-522
    Protected {
        id: NoteId,
        /// L'ancien mode, puis le nouveau.
        modes: [Protection; 2],
        result: Result<Option<FileState>, Failure>,
    },
    /// RG-358, « Utiliser le fichier », puis « Conserver la version affichée ».
    Taken(NoteId, Box<Result<Stored, ReadProblem>>),
    KeptMine {
        id: NoteId,
        other: Option<Entry>,
        result: Result<FileState, Failure>,
    },
    Removed(NoteId, Result<(), Failure>),
    Restored(NoteId, Result<(), Failure>),
    /// Celles qui ont pu l'être, sur le nombre demandé.
    Erased(Vec<NoteId>, usize),
    IndexSaved,
    /// RG-397 : le nombre de notes, et leur taille.
    Measured(usize, u64),
}

/// RG-420 : ce qui reste d'une note libérée, en plus de son fichier.
pub struct Resting {
    history: History,
    /// L'historique ne vaut que pour ce texte-là.
    size: [usize; 2],
}

impl Resting {
    pub(in crate::tools::notepad::ui) fn undo_memory(&self) -> usize {
        self.history.occupied()
    }

    fn new(editing: Editing) -> Self {
        Self {
            size: size(editing.text()),
            history: editing.into_history(),
        }
    }
}

fn size(text: &NoteText) -> [usize; 2] {
    [text.lines().len(), text.bytes()]
}

impl NotepadTool {
    /// Confie une tâche au thread. `ctx` : la fenêtre se redessine à la fin.
    pub(in crate::tools::notepad::ui) fn queue(
        &mut self,
        ctx: &Context,
        task: impl FnOnce(&NoteFiles) -> DiskEnd + Send + 'static,
    ) {
        let Some(files) = self.files.clone() else {
            return;
        };
        let sender = self.ends.0.clone();
        let pause = self.pause.clone();
        let ctx = ctx.clone();
        self.worker.queue(move || {
            let start = Instant::now();
            pause();
            let end = task(&files);
            // L'outil a disparu : personne n'attend plus la réponse.
            let _ = sender.send((end, start.elapsed()));
            ctx.request_repaint();
        });
    }

    /// Au premier affichage de l'outil, pour ne pas ralentir l'ouverture de l'appli.
    pub(in crate::tools::notepad) fn open_once(&mut self, ctx: &Context) {
        if std::mem::replace(&mut self.was_shown, true) {
            return;
        }
        if self.files.is_some() {
            let today = (self.today)();
            let kept = self.settings.trash_kept;
            self.queue(ctx, move |files| {
                DiskEnd::Opened(Box::new(files.open(today, kept)))
            });
        } else {
            self.list = Some(NoteList::default());
        }
    }

    pub(super) fn opened(&mut self, ctx: &Context, opening: Opening) {
        let Opening {
            notes,
            trash,
            index,
            has_renamed_files,
        } = opening;
        self.has_renamed_files = has_renamed_files;
        self.panel.is_hidden = index.is_panel_hidden;
        self.panel.splitter =
            notes_panel::notes_splitter(index.panel_width).with_old_size(index.panel_size);
        self.panel.is_folded = [index.is_open_folded, index.is_all_folded];
        self.list = Some(NoteList::new(notes, trash, &index));
        self.written_index = index;
        self.show_current_tab(ctx);
    }

    // --- Afficher (RG-351) ---

    pub(in crate::tools::notepad::ui) fn show_note(&mut self, ctx: &Context, id: NoteId) {
        self.panel.is_trash_shown = false;
        self.searches.wanted = None;
        if let Some(list) = &mut self.list {
            list.show(id);
            self.show_current_tab(ctx);
        }
    }

    /// Met à l'écran la note de l'onglet affiché. Elle est lue si elle n'est pas en mémoire.
    pub(in crate::tools::notepad::ui) fn show_current_tab(&mut self, ctx: &Context) {
        self.is_index_touched = true;
        let shown = self.list.as_ref().and_then(NoteList::shown);
        if let Some(note) = &mut self.note
            && Some(note.id) == shown
        {
            note.take_focus();
            return;
        }
        self.put_away();
        // RG-356 : sans attendre le délai.
        self.save_now(ctx);
        let Some(id) = shown else { return };
        // RG-526 : elle attend seulement d'être enregistrée.
        if self.encryption.locking.contains_key(&id) {
            return;
        }
        match self.others.remove(&id) {
            Some(note) => self.display(note),
            None => self.read(ctx, id),
        }
    }

    pub(super) fn display(&mut self, mut note: OpenNote) {
        self.showings += 1;
        note.shown_at = self.showings;
        self.note = Some(note);
    }

    /// La note quitte l'écran, mais reste en mémoire.
    pub(in crate::tools::notepad::ui) fn put_away(&mut self) {
        let Some(mut note) = self.note.take() else {
            return;
        };
        // Ce message ne vaut que pour la note affichée.
        self.undo
            .take_if(|(_, undo)| matches!(undo, Undo::Accordion(_)));
        self.picked_day = None;
        self.link_bubble = None;
        note.refused_paste = None;
        if let Some(search) = &mut note.search {
            search.rest();
        }
        if let View::Source(source) = &mut note.view {
            source.rest();
        }
        let position = note.position();
        // RG-353 : seule la note affichée est mise en page.
        note.editor = NoteEditor::at_line(position.top_line);
        if let Some(list) = &mut self.list {
            list.set_position(note.id, position);
        }
        self.others.insert(note.id, note);
    }

    fn read(&mut self, ctx: &Context, id: NoteId) {
        if !self.unreadable.contains_key(&id) && self.reading.insert(id) {
            self.queue(ctx, move |files| {
                DiskEnd::Read(id, Box::new(files.load(id)))
            });
        }
    }

    pub(super) fn was_read(&mut self, id: NoteId, result: Result<Stored, ReadProblem>) {
        self.reading.remove(&id);
        let is_loaded = self.loaded_note(id).is_some();
        // L'onglet a pu être fermé entre-temps.
        let Some(list) = self.list.as_mut().filter(|list| list.has_tab(id)) else {
            return;
        };
        if is_loaded {
            return;
        }
        // La vérification n'est plus valable depuis que la lecture a commencé.
        let files = self.files.as_ref();
        let is_locked = files.is_none_or(|files| files.unlocked_at(id).is_none());
        let result = result.and_then(|stored| match stored.note.protection.method() {
            Some(method) if is_locked => Err(ReadProblem::Locked(method)),
            _ => Ok(stored),
        });
        match result {
            // RG-526
            Err(ReadProblem::Locked(method)) => {
                list.set_protection(id, Protection::with(method));
                self.unreadable.insert(id, ReadProblem::Locked(method));
            }
            Ok(stored) => {
                if !stored.note.name.trim().is_empty() {
                    list.rename(id, &stored.note.name);
                }
                list.set_protection(id, stored.note.protection);
                let position = list.position(id);
                let resting = self.resting.remove(&id);
                let format = list.format(id);
                let saved_at = stored.saved_at();
                let mut note = OpenNote::stored(id, stored.note, position, format);
                note.keeping = Keeping::loaded(saved_at, stored.is_backup);
                // RG-577 : il a pu changer hors de l'appli.
                if let Some(file) = stored.file {
                    list.saved(id, file);
                }
                list.set_backup(id, stored.is_backup);
                if let Some(resting) = resting
                    && stored.is_unchanged
                    && resting.size == size(note.editing.text())
                {
                    note.editing = note.editing.with_history(resting.history);
                }
                self.arrive(note);
            }
            Err(problem) => {
                if let ReadProblem::Format(_) | ReadProblem::NotText = problem {
                    list.unreadable(id);
                }
                self.unreadable.insert(id, problem);
                self.logger.write(Event::ContentUnreadable { tool: NAME });
            }
        }
    }

    /// Une note qui vient d'être lue : son onglet est peut-être affiché.
    pub(in crate::tools::notepad::ui) fn arrive(&mut self, note: OpenNote) {
        let shown = self.list.as_ref().and_then(NoteList::shown);
        if shown == Some(note.id) {
            self.display(note);
        } else {
            self.others.insert(note.id, note);
        }
    }

    // --- Libérer ---

    /// RG-419 : une note sans onglet quitte la mémoire dès qu'elle est enregistrée.
    pub(super) fn forget_closed_notes(&mut self) {
        let Some(list) = &mut self.list else { return };
        self.others.retain(|id, note| {
            if list.has_tab(*id) || note.keeping.is_unsaved() {
                return true;
            }
            // RG-354 : jamais modifiée, elle n'a pas de fichier.
            if !note.keeping.has_file() {
                list.take(*id);
            }
            false
        });
        self.resting.retain(|id, _| list.has_tab(*id));
        self.unreadable.retain(|id, _| list.has_tab(*id));
        self.forget_left_files();
    }

    /// RG-353, RG-459 : au-delà de la limite, celle affichée depuis le plus longtemps.
    pub(super) fn free_memory(&mut self, ctx: &Context) {
        let Some(limit) = self.memory_limit() else {
            return;
        };
        let keeps_unsaved = self.settings.keeps_unsaved;
        while self.loaded().map(OpenNote::bytes).sum::<usize>() > limit {
            let free = self.others.values().filter(|note| {
                let keeping = &note.keeping;
                // Une note qui n'a pas pu être enregistrée reste en mémoire (RG-357).
                keeping.failure().is_none()
                    && note.bytes() > 0
                    // RG-461 : sans copie de secours, son texte serait perdu.
                    && (!keeping.is_waiting_for_me()
                        || (!keeps_unsaved && !keeping.has_failed_backup()))
            });
            let Some(id) = free.min_by_key(|note| note.shown_at).map(|note| note.id) else {
                return;
            };
            let keeping = &self.others[&id].keeping;
            let can_leave =
                !keeping.is_unsaved() || (keeping.is_waiting_for_me() && keeping.is_backed_up());
            if !can_leave {
                // Elle sera libérée une fois enregistrée, ou copiée.
                if keeping.due(0).is_some() {
                    self.save(ctx, id);
                } else if keeping.backup_due(0).is_some() {
                    self.back_up(ctx, id);
                }
                return;
            }
            self.release(id);
        }
    }

    /// Cette note quitte la mémoire. Elle est relue à son prochain affichage.
    pub(in crate::tools::notepad::ui) fn release(&mut self, id: NoteId) {
        if let Some(mut note) = self.others.remove(&id) {
            if let Some(list) = &mut self.list {
                list.set_bytes(id, note.shown_editing().text().bytes());
            }
            // RG-466 : ce que le source a changé reste annulable. RG-469 : avec une erreur, la note se
            // rouvrira dans le source, et cet historique n'est plus le sien.
            if note.leave_source() {
                self.resting.insert(id, Resting::new(note.editing));
            }
        }
    }
}

impl OpenNote {
    /// Une note qui n'a pas encore de fichier.
    pub(in crate::tools::notepad::ui) fn new(id: NoteId, lines: Lines) -> Self {
        Self {
            id,
            editing: Editing::new(lines),
            editor: NoteEditor::at_line(0),
            keeping: Keeping::new(false),
            seen_revision: [0; 2],
            problem: None,
            view: View::Note,
            last_source: None,
            counts: Counts::default(),
            selected: SelectedCount::default(),
            search: None,
            refused_paste: None,
            outside: None,
            shown_at: 0,
        }
    }

    /// `outside` : un fichier modifié sur place (RG-445).
    pub(super) fn stored(
        id: NoteId,
        stored: Note,
        position: Position,
        outside: Option<FileFormat>,
    ) -> Self {
        let mut note = Self {
            editor: NoteEditor::at_line(position.top_line),
            keeping: Keeping::new(true),
            outside,
            ..Self::new(id, Lines::new())
        };
        note.editing = match outside {
            Some(FileFormat::Text) => Editing::of_block(stored.lines),
            _ => Editing::new(stored.lines),
        };
        if outside == Some(FileFormat::Markdown) {
            note.editing.keep_to_markdown();
        }
        let cursor = note.editing.text().nearest(position.cursor());
        note.editing.restore_cursor(cursor);
        note.open_source(stored.source);
        note
    }

    /// RG-444 : ce qui devient une note, ou un export.
    pub(in crate::tools::notepad::ui) fn as_note(&self, lines: Lines) -> Lines {
        match self.outside {
            Some(format) => format.as_note(lines),
            None => lines,
        }
    }

    pub(super) fn position(&self) -> Position {
        let cursor = self.editing.selection().cursor;
        Position {
            cursor_line: cursor.line,
            cursor_at: cursor.at,
            top_line: self.editor.top_line(),
        }
    }
}
