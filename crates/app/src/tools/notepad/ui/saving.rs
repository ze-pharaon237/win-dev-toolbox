//! Enregistrer les notes et l'index, dans le thread de l'outil (F-71, RG-355 à RG-358, RG-360).
//! L'interface n'attend jamais, sauf à la fermeture.

use std::time::Duration;

use eframe::egui::Context;

use super::loading::DiskEnd;
use crate::{
    core::logger::{Event, TaskEnd},
    tools::notepad::{
        NAME, NotepadTool, OpenNote, SLOW,
        domain::{
            keeping::Failure,
            note_format::Note,
            note_index::{Index, NoteId, Position},
        },
    },
};

/// La fenêtre se réveille juste après l'heure prévue, jamais juste avant.
const MARGIN: f64 = 0.02;

impl NotepadTool {
    /// À chaque image : les réponses du thread, puis les enregistrements dont c'est l'heure (RG-356).
    pub(in crate::tools::notepad) fn follow_disk(&mut self, ctx: &Context) {
        while let Ok((end, elapsed)) = self.ends.1.try_recv() {
            let has_failed = self.receive(ctx, end);
            // RG-43 : un échec a déjà sa ligne.
            if elapsed > SLOW && !has_failed {
                self.logger.write(Event::Task {
                    tool: NAME,
                    end: TaskEnd::Done,
                    elapsed,
                });
            }
        }
        let now = ctx.input(|input| input.time);
        self.notice_changes(now);
        let mut due_notes = Vec::new();
        for note in self.loaded() {
            match note.keeping.due(note.editing.text().bytes()) {
                Some(due) if now >= due => due_notes.push(note.id),
                Some(due) => {
                    ctx.request_repaint_after(Duration::from_secs_f64(due - now + MARGIN));
                }
                None => {}
            }
        }
        for id in due_notes {
            self.save(ctx, id);
        }
        self.forget_closed_notes();
        self.free_memory(ctx);
        self.save_index(ctx);
    }

    pub(super) fn notice_changes(&mut self, now: f64) {
        let has_folder = self.files.is_some();
        for note in self.loaded_mut() {
            if note.seen_revision != note.editing.revision() {
                note.seen_revision = note.editing.revision();
                note.changed(now, has_folder);
            }
        }
    }

    /// Ce qu'il faut écrire dans le fichier. Les lignes sont partagées, pas recopiées.
    pub(super) fn content(&self, note: &OpenNote) -> Note {
        let name = self.list.as_ref().map(|list| list.name(note.id));
        Note {
            name: name.unwrap_or_default().to_owned(),
            lines: note.editing.text().lines().clone(),
        }
    }

    pub(super) fn save(&mut self, ctx: &Context, id: NoteId) {
        let Some(note) = self.loaded_note(id) else {
            return;
        };
        note.keeping.started();
        let content = self.loaded().find(|note| note.id == id);
        let Some(content) = content.map(|note| self.content(note)) else {
            return;
        };
        self.queue(ctx, move |files| {
            DiskEnd::Saved(id, files.save(id, &content))
        });
    }

    /// RG-355 : seulement s'il a changé.
    fn save_index(&mut self, ctx: &Context) {
        if !std::mem::take(&mut self.is_index_touched) {
            return;
        }
        let Some(list) = &mut self.list else { return };
        if let Some(note) = &self.note {
            list.set_position(note.id, note.position());
        }
        let index = Index {
            is_panel_hidden: self.is_panel_hidden,
            panel_size: self.panel.size(),
            ..list.index()
        };
        if index != self.written_index {
            self.written_index = index.clone();
            self.queue(ctx, move |files| {
                files.save_index(&index);
                DiskEnd::IndexSaved
            });
        }
    }

    /// Rend vrai pour un échec.
    fn receive(&mut self, ctx: &Context, end: DiskEnd) -> bool {
        match end {
            DiskEnd::Opened(opening) => self.opened(ctx, *opening),
            DiskEnd::Read(id, result) => self.was_read(id, *result),
            DiskEnd::Copied {
                id,
                result,
                is_import,
            } => return self.was_copied(ctx, id, *result, is_import),
            DiskEnd::Saved(id, result) => return self.was_saved(ctx, id, result),
            DiskEnd::Renamed { id, names, result } => return self.was_renamed(id, &names, result),
            DiskEnd::Taken(id, result) => match *result {
                Ok(stored) => {
                    if let (Some(list), Some(note)) = (&mut self.list, &mut self.note)
                        && note.id == id
                    {
                        list.rename(id, &stored.note.name);
                        let shown_at = note.shown_at;
                        let outside = note.outside;
                        let position = Position::default();
                        *note = OpenNote::stored(id, stored.note.lines, position, outside);
                        note.shown_at = shown_at;
                    }
                }
                Err(problem) => {
                    self.logger.write(Event::ContentUnreadable { tool: NAME });
                    if let Some(note) = self.loaded_note(id) {
                        note.problem = Some(problem);
                        note.keeping.finished(Err(Failure::ChangedOutside));
                    }
                }
            },
            DiskEnd::KeptMine { id, other, result } => {
                if let (Some(list), Some(other)) = (&mut self.list, other) {
                    list.add(other);
                }
                return self.was_saved(ctx, id, result);
            }
            DiskEnd::Removed(id, result) => return self.was_removed(ctx, id, result),
            DiskEnd::Restored(id, result) => return self.was_restored(id, result),
            DiskEnd::Erased(ids, asked) => return self.were_erased(&ids, asked),
            DiskEnd::IndexSaved => {}
            DiskEnd::Measured(count, bytes) => self.measured = Some((count, bytes)),
        }
        false
    }

    fn was_saved(&mut self, ctx: &Context, id: NoteId, result: Result<i64, Failure>) -> bool {
        self.is_index_touched = true;
        if let Some(note) = self.loaded_note(id) {
            note.keeping.finished(result.map(drop));
        }
        let Some(list) = &mut self.list else {
            return false;
        };
        let has_tab = list.has_tab(id);
        match result {
            Ok(modified) => list.saved(id, modified),
            Err(_) => {
                self.write_failure();
                // RG-419 : la raison est dans la barre du bas de la note.
                if !has_tab && self.loaded_note(id).is_some() {
                    self.show_note(ctx, id);
                }
            }
        }
        result.is_err()
    }

    pub(super) fn write_failure(&self) {
        self.logger.write(Event::ContentNotSaved { tool: NAME });
    }

    /// RG-358 : l'autre version passe dans une nouvelle note, puis la mienne est enregistrée.
    pub(in crate::tools::notepad) fn keep_mine(&mut self, ctx: &Context) {
        let (Some(list), Some(note)) = (&mut self.list, &mut self.note) else {
            return;
        };
        note.keeping.started();
        note.problem = None;
        note.editor.take_focus();
        let id = note.id;
        let new_id = list.new_id();
        let Some(content) = self.note.as_ref().map(|note| self.content(note)) else {
            return;
        };
        self.queue(ctx, move |files| {
            let (other, result) = match files.move_aside(id, new_id) {
                Ok(other) => (other, files.save(id, &content)),
                Err(failure) => (None, Err(failure)),
            };
            DiskEnd::KeptMine { id, other, result }
        });
    }

    pub(in crate::tools::notepad) fn take_file(&mut self, ctx: &Context) {
        let Some(note) = &mut self.note else { return };
        note.keeping.started();
        let id = note.id;
        self.queue(ctx, move |files| {
            DiskEnd::Taken(id, Box::new(files.read(id)))
        });
    }

    /// Sans attendre le délai : je quitte une note, l'outil ou l'appli.
    pub(in crate::tools::notepad) fn save_now(&mut self, ctx: &Context) {
        self.notice_changes(ctx.input(|input| input.time));
        let unsaved = self
            .loaded()
            .filter(|note| note.keeping.due(0).is_some())
            .map(|note| note.id);
        for id in unsaved.collect::<Vec<_>>() {
            self.save(ctx, id);
        }
        self.is_index_touched = true;
    }

    /// RG-355, RG-357 : attend le disque. Rend vrai si tout est enregistré.
    pub(in crate::tools::notepad) fn save_before_closing(&mut self, ctx: &Context) -> bool {
        // Un enregistrement est peut-être en cours, et une note a pu changer depuis.
        self.worker.finish();
        self.follow_disk(ctx);
        // RG-357 : un dernier essai, même après un échec.
        for note in self.loaded_mut() {
            if note.keeping.is_unsaved() {
                note.keeping.changed(0.0);
            }
        }
        self.save_now(ctx);
        self.worker.finish();
        self.follow_disk(ctx);
        // L'index vient d'être confié au thread.
        self.worker.finish();
        !self.loaded().any(|note| note.keeping.is_unsaved())
    }
}

impl OpenNote {
    /// RG-41 : sans dossier modifiable, la note reste en mémoire, et la barre du bas le dit.
    pub(super) fn changed(&mut self, now: f64, has_folder: bool) {
        self.keeping.changed(now);
        if !has_folder {
            self.keeping.finished(Err(Failure::ReadOnlyFolder));
        }
    }
}
