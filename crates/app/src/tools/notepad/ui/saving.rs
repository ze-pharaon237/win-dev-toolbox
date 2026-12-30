//! Ouvrir et enregistrer la note, dans le thread de l'outil (F-71, RG-360). L'interface n'attend
//! jamais, sauf à la fermeture.

use std::time::{Duration, Instant};

use eframe::egui::Context;

use super::note_editor::NoteEditor;
use crate::{
    core::logger::{Event, TaskEnd},
    tools::notepad::{
        NAME, NotepadTool, OpenNote, SLOW, TasksLeft, View,
        domain::{
            editing::{Editing, Selection},
            keeping::{Failure, Keeping},
            note_files::{NoteFiles, NoteId, Opening, Position, ReadProblem, Stamp, Stored},
            note_format::Note,
        },
        texts::Texts,
    },
};

/// Ce que le thread a terminé.
pub enum DiskEnd {
    Opened(Box<Opening>),
    Saved(Result<Stamp, Failure>),
    /// RG-358, « Prendre le fichier ».
    Taken(Box<Result<Stored, ReadProblem>>),
}

/// La fenêtre se réveille juste après l'heure prévue, jamais juste avant.
const MARGIN: f64 = 0.02;

impl NotepadTool {
    /// Confie une tâche au thread. `ctx` : la fenêtre se redessine à la fin.
    fn queue(&mut self, ctx: &Context, task: impl FnOnce(&NoteFiles) -> DiskEnd + Send + 'static) {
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
    pub(in crate::tools::notepad) fn open_once(&mut self, ctx: &Context, texts: &Texts) {
        if std::mem::replace(&mut self.was_shown, true) {
            return;
        }
        self.first_name.clone_from(&texts.first_note);
        if self.files.is_some() {
            self.queue(ctx, |files| DiskEnd::Opened(Box::new(files.open())));
        } else {
            self.note = Some(OpenNote::empty(1, &self.first_name));
        }
    }

    /// À chaque image : les réponses du thread, puis l'enregistrement s'il est l'heure (RG-356).
    pub(in crate::tools::notepad) fn follow_disk(&mut self, ctx: &Context) {
        while let Ok((end, elapsed)) = self.ends.1.try_recv() {
            self.receive(end, elapsed);
        }
        let now = ctx.input(|input| input.time);
        self.notice_changes(now);
        let Some(note) = &self.note else { return };
        let Some(due) = note.keeping.due(note.editing.text().bytes()) else {
            return;
        };
        if now >= due {
            self.save(ctx);
        } else {
            ctx.request_repaint_after(Duration::from_secs_f64(due - now + MARGIN));
        }
    }

    fn notice_changes(&mut self, now: f64) {
        let Some(note) = &mut self.note else { return };
        if note.seen_revision == note.editing.revision() {
            return;
        }
        note.seen_revision = note.editing.revision();
        note.keeping.changed(now);
        // RG-41 : la note reste en mémoire, et la barre du bas le dit.
        if self.files.is_none() {
            note.keeping.finished(Err(Failure::ReadOnlyFolder));
        }
    }

    fn save(&mut self, ctx: &Context) {
        let Some(note) = &mut self.note else { return };
        note.keeping.started();
        let (id, content, known, position) = note.snapshot();
        self.queue(ctx, move |files| {
            let result = files.save(id, &content, known);
            if result.is_ok() {
                files.save_position(id, position);
            }
            DiskEnd::Saved(result)
        });
    }

    fn receive(&mut self, end: DiskEnd, elapsed: Duration) {
        let mut has_failed = false;
        match end {
            DiskEnd::Opened(opening) => self.open(*opening),
            DiskEnd::Saved(result) => {
                has_failed = result.is_err();
                if has_failed {
                    self.logger.write(Event::ContentNotSaved { tool: NAME });
                }
                if let Some(note) = &mut self.note {
                    note.stamp = result.ok().or(note.stamp);
                    note.keeping.finished(result.map(drop));
                }
            }
            DiskEnd::Taken(result) => match *result {
                Ok(stored) => {
                    if let Some(note) = &self.note {
                        let id = note.id;
                        self.note = Some(OpenNote::stored(id, stored, Position::default()));
                    }
                }
                Err(problem) => {
                    self.report_unreadable();
                    if let Some(note) = &mut self.note {
                        note.problem = Some(problem);
                        note.keeping.finished(Err(Failure::ChangedOutside));
                    }
                }
            },
        }
        // RG-43 : un échec a déjà sa ligne.
        if elapsed > SLOW && !has_failed {
            self.logger.write(Event::Task {
                tool: NAME,
                end: TaskEnd::Done,
                elapsed,
            });
        }
    }

    fn open(&mut self, opening: Opening) {
        let Opening {
            id,
            stored,
            position,
            problem,
        } = opening;
        if problem.is_some() {
            self.report_unreadable();
        }
        let mut note = match stored {
            Some(stored) => OpenNote::stored(id, stored, position),
            None => OpenNote::empty(id, &self.first_name),
        };
        note.problem = problem;
        self.note = Some(note);
    }

    fn report_unreadable(&self) {
        self.logger.write(Event::ContentUnreadable { tool: NAME });
    }

    /// RG-358 : l'autre version passe dans une nouvelle note, puis la mienne est enregistrée.
    pub(in crate::tools::notepad) fn keep_mine(&mut self, ctx: &Context) {
        let Some(note) = &mut self.note else { return };
        note.keeping.started();
        note.problem = None;
        note.editor.take_focus();
        let (id, content, ..) = note.snapshot();
        self.queue(ctx, move |files| {
            let result = files.move_aside(id);
            DiskEnd::Saved(result.and_then(|()| files.save(id, &content, None)))
        });
    }

    pub(in crate::tools::notepad) fn take_file(&mut self, ctx: &Context) {
        let Some(note) = &mut self.note else { return };
        note.keeping.started();
        let id = note.id;
        self.queue(ctx, move |files| DiskEnd::Taken(Box::new(files.read(id))));
    }

    /// Sans attendre le délai : je quitte l'outil, ou l'appli.
    pub(in crate::tools::notepad) fn save_now(&mut self, ctx: &Context) {
        self.notice_changes(ctx.input(|input| input.time));
        let Some(note) = &self.note else { return };
        if note.keeping.due(0).is_some() {
            self.save(ctx);
        }
    }

    /// RG-355, RG-357 : attend le disque. Rend vrai si tout est enregistré.
    pub(in crate::tools::notepad) fn save_before_closing(&mut self, ctx: &Context) -> bool {
        // Un enregistrement est peut-être en cours, et la note a pu changer depuis.
        self.worker.finish();
        self.follow_disk(ctx);
        // RG-357 : un dernier essai, même après un échec.
        if let Some(note) = &mut self.note
            && note.keeping.is_unsaved()
        {
            note.keeping.changed(0.0);
        }
        self.save_now(ctx);
        self.worker.finish();
        self.follow_disk(ctx);
        let Some(note) = &self.note else { return true };
        if note.keeping.is_unsaved() {
            return false;
        }
        if let (Some(files), Some(_)) = (&self.files, note.stamp) {
            files.save_position(note.id, note.position());
        }
        true
    }
}

impl OpenNote {
    fn empty(id: NoteId, name: &str) -> Self {
        Self {
            id,
            name: name.to_owned(),
            editing: Editing::new(Vec::new()),
            editor: NoteEditor::at_line(0),
            stamp: None,
            keeping: Keeping::new(false),
            seen_revision: 0,
            problem: None,
            view: View::Note,
            tasks_left: TasksLeft::default(),
        }
    }

    fn stored(id: NoteId, stored: Stored, position: Position) -> Self {
        let Stored { note, stamp } = stored;
        let mut editing = Editing::new(note.lines);
        let cursor = editing.text().nearest(position.cursor());
        editing.select(Selection::at(cursor));
        Self {
            name: note.name,
            editing,
            editor: NoteEditor::at_line(position.top_line),
            stamp: Some(stamp),
            keeping: Keeping::new(true),
            ..Self::empty(id, "")
        }
    }

    /// De quoi écrire la note pendant que je continue. Les lignes sont partagées, pas recopiées.
    fn snapshot(&self) -> (NoteId, Note, Option<Stamp>, Position) {
        let content = Note {
            name: self.name.clone(),
            lines: self.editing.text().lines().clone(),
        };
        (self.id, content, self.stamp, self.position())
    }

    fn position(&self) -> Position {
        let cursor = self.editing.selection().cursor;
        Position {
            cursor_line: cursor.line,
            cursor_at: cursor.at,
            top_line: self.editor.top_line(),
        }
    }
}
