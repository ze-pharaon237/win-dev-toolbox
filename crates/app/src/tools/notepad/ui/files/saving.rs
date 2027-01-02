//! Enregistrer les notes et l'index, dans le thread de l'outil (F-71, RG-355 à RG-358, RG-360, RG-450 à RG-458).
//! L'interface n'attend jamais, sauf à la fermeture.

use std::time::Duration;

use eframe::egui::Context;

use super::loading::DiskEnd;
use crate::{
    core::logger::{Event, TaskEnd},
    tools::notepad::{
        NAME, NotepadTool, OpenNote, SLOW, View,
        domain::{
            markdown::note_format::Note,
            notes::{
                keeping::{Failure, Keeping},
                note_files::FileState,
                note_index::{Index, NoteId, Position},
            },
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
        let is_due = |due: Option<f64>| match due {
            Some(due) if now >= due => true,
            Some(due) => {
                ctx.request_repaint_after(Duration::from_secs_f64(due - now + MARGIN));
                false
            }
            None => false,
        };
        let (mut due_notes, mut due_backups) = (Vec::new(), Vec::new());
        for note in self.loaded() {
            let bytes = note.shown_editing().text().bytes();
            if is_due(note.keeping.due(bytes)) {
                due_notes.push(note.id);
            } else if is_due(note.keeping.backup_due(bytes)) {
                due_backups.push(note.id);
            }
        }
        for id in due_notes {
            self.save(ctx, id);
        }
        for id in due_backups {
            self.back_up(ctx, id);
        }
        self.forget_closed_notes();
        self.free_memory(ctx);
        self.save_index(ctx);
    }

    pub(in crate::tools::notepad::ui) fn notice_changes(&mut self, now: f64) {
        let has_folder = self.files.is_some();
        let (saves_notes, saves_files) = (self.settings.saves_notes, self.settings.saves_files);
        for note in self.loaded_mut() {
            // RG-450
            let is_automatic = match note.outside {
                None => saves_notes,
                Some(_) => saves_files,
            };
            note.keeping.set_manual(!is_automatic);
            if note.seen_revision != note.revision() {
                note.seen_revision = note.revision();
                note.changed(now, has_folder);
            }
        }
    }

    /// Ce qu'il faut écrire dans le fichier. Les lignes sont partagées, pas recopiées.
    pub(in crate::tools::notepad::ui) fn content(&self, note: &OpenNote) -> Note {
        let name = self.list.as_ref().map(|list| list.name(note.id));
        Note {
            name: name.unwrap_or_default().to_owned(),
            lines: note.editing.text().lines().clone(),
            source: match &note.view {
                View::Source(view) => Some(view.source()),
                _ => None,
            },
            file_text: note.editing.file_text().cloned(),
            // RG-524
            protection: self
                .list
                .as_ref()
                .map(|list| list.protection(note.id))
                .unwrap_or_default(),
        }
    }

    pub(in crate::tools::notepad::ui) fn save(&mut self, ctx: &Context, id: NoteId) {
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

    /// RG-458 : la note attend toujours que je l'enregistre.
    pub(in crate::tools::notepad::ui) fn back_up(&mut self, ctx: &Context, id: NoteId) {
        let Some(note) = self.loaded_note(id) else {
            return;
        };
        note.keeping.backup_started();
        let content = self.loaded().find(|note| note.id == id);
        let Some(content) = content.map(|note| self.content(note)) else {
            return;
        };
        self.queue(ctx, move |files| {
            DiskEnd::BackedUp(id, files.back_up(id, &content).is_ok())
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
            is_panel_hidden: self.panel.is_hidden,
            panel_width: self.panel.splitter.size(),
            is_open_folded: self.panel.is_folded[0],
            is_all_folded: self.panel.is_folded[1],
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
                imported,
            } => return self.was_copied(ctx, id, *result, imported),
            DiskEnd::Saved(id, result) => return self.was_saved(ctx, id, result),
            DiskEnd::BackedUp(id, is_written) => return self.was_backed_up(id, is_written),
            DiskEnd::BackupForgotten(id) => {
                if let Some(list) = &mut self.list {
                    list.set_backup(id, false);
                }
                self.is_index_touched = true;
            }
            DiskEnd::Renamed { id, names, result } => return self.was_renamed(id, &names, result),
            DiskEnd::Protected { id, modes, result } => {
                return self.was_protected(ctx, id, modes, result);
            }
            DiskEnd::Taken(id, result) => match *result {
                Ok(stored) => {
                    if let (Some(list), Some(note)) = (&mut self.list, &mut self.note)
                        && note.id == id
                    {
                        list.rename(id, &stored.note.name);
                        list.set_backup(id, false);
                        list.set_protection(id, stored.note.protection);
                        let shown_at = note.shown_at;
                        let outside = note.outside;
                        let position = Position::default();
                        let saved_at = stored.saved_at();
                        if let Some(file) = stored.file {
                            list.saved(id, file);
                        }
                        *note = OpenNote::stored(id, stored.note, position, outside);
                        note.shown_at = shown_at;
                        note.keeping = Keeping::loaded(saved_at, false);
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

    fn was_saved(&mut self, ctx: &Context, id: NoteId, result: Result<FileState, Failure>) -> bool {
        self.is_index_touched = true;
        if let Some(note) = self.loaded_note(id) {
            note.keeping.finished(result.map(drop));
            if let Ok(file) = result {
                note.keeping.saved_on(file.modified);
            }
        }
        let Some(list) = &mut self.list else {
            return false;
        };
        let (has_tab, has_backup) = (list.has_tab(id), list.has_backup(id));
        match result {
            Ok(file) => {
                list.saved(id, file);
                list.set_backup(id, false);
            }
            Err(_) => {
                self.write_failure();
                let is_loaded = self.loaded_note(id).is_some();
                // RG-419 : la raison est dans la barre du bas de la note. RG-457 : une note qui n'était pas
                // en mémoire revient à l'écran avec sa copie de secours.
                if (is_loaded && !has_tab) || (!is_loaded && has_backup) {
                    self.show_note(ctx, id);
                }
            }
        }
        result.is_err()
    }

    fn was_backed_up(&mut self, id: NoteId, is_written: bool) -> bool {
        if let Some(note) = self.loaded_note(id) {
            note.keeping.backup_finished(is_written);
        }
        if is_written {
            if let Some(list) = &mut self.list {
                list.set_backup(id, true);
            }
            self.is_index_touched = true;
        } else {
            self.write_failure();
        }
        !is_written
    }

    pub(in crate::tools::notepad::ui) fn write_failure(&self) {
        self.logger.write(Event::ContentNotSaved { tool: NAME });
    }

    /// RG-358 : l'autre version passe dans une nouvelle note, puis la mienne est enregistrée.
    pub(in crate::tools::notepad) fn keep_mine(&mut self, ctx: &Context) {
        let (Some(list), Some(note)) = (&mut self.list, &mut self.note) else {
            return;
        };
        note.keeping.started();
        note.problem = None;
        note.take_focus();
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
            DiskEnd::Taken(id, Box::new(files.take(id)))
        });
    }

    /// Sans attendre le délai : je quitte une note, l'outil ou l'appli.
    pub(in crate::tools::notepad) fn save_now(&mut self, ctx: &Context) {
        self.notice_changes(ctx.input(|input| input.time));
        let notes: Vec<_> = self
            .loaded()
            .map(|note| {
                let keeping = &note.keeping;
                (note.id, keeping.due(0), keeping.backup_due(0))
            })
            .collect();
        for (id, due, backup_due) in notes {
            if due.is_some() {
                self.save(ctx, id);
            } else if backup_due.is_some() {
                self.back_up(ctx, id);
            }
        }
        self.is_index_touched = true;
    }

    /// RG-355, RG-357 : attend le disque. Rend vrai si tout est enregistré.
    pub(in crate::tools::notepad) fn save_before_closing(&mut self, ctx: &Context) -> bool {
        // Un enregistrement est peut-être en cours, et une note a pu changer depuis.
        self.worker.finish();
        self.follow_disk(ctx);
        self.apply_closing_answer(ctx);
        self.save_all_now(ctx);
        !self.loaded().any(|note| note.keeping.is_unsaved())
    }

    /// RG-767 : tout ce qui attend, sans rien fermer. Avec l'enregistrement manuel, la copie de secours. Rend
    /// faux si le disque ou Windows a refusé.
    pub(in crate::tools::notepad) fn save_all(&mut self, ctx: &Context) -> bool {
        self.worker.finish();
        self.follow_disk(ctx);
        self.save_all_now(ctx);
        !self.loaded().any(|note| {
            let keeping = &note.keeping;
            keeping.is_unsaved() && !(keeping.is_waiting_for_me() && keeping.is_backed_up())
        })
    }

    fn save_all_now(&mut self, ctx: &Context) {
        // RG-357 : un dernier essai, même après un échec.
        for note in self.loaded_mut() {
            if note.keeping.is_unsaved() && !note.keeping.is_manual() {
                note.keeping.changed(0.0);
            }
        }
        self.save_now(ctx);
        self.worker.finish();
        self.follow_disk(ctx);
        // L'index vient d'être confié au thread.
        self.worker.finish();
    }

    /// RG-457. Sans réponse, une note qui m'attend empêche de fermer.
    fn apply_closing_answer(&mut self, ctx: &Context) {
        let answer = self.saves_at_closing.take();
        let mut has_discarded = false;
        for id in self.waiting_notes() {
            match answer.filter(|_| self.is_question_needed(id)) {
                Some(true) => self.save_waiting(ctx, id),
                None if self.is_question_needed(id) => {}
                _ => {
                    self.discard(ctx, id);
                    has_discarded = true;
                }
            }
        }
        if has_discarded {
            // Un autre outil peut encore garder l'appli ouverte.
            self.show_current_tab(ctx);
        }
    }
}

impl OpenNote {
    /// RG-41 : sans dossier modifiable, la note reste en mémoire, et la barre du bas le dit.
    pub(in crate::tools::notepad::ui) fn changed(&mut self, now: f64, has_folder: bool) {
        self.keeping.changed(now);
        if !has_folder {
            self.keeping.finished(Err(Failure::ReadOnlyFolder));
        }
    }
}
