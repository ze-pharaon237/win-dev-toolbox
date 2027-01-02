//! Le code source de la note, à la place de sa mise en forme (ADR 0048, RG-462 à RG-469).

use std::{sync::Arc, time::Duration};

use eframe::egui::{Context, Rect, Ui};

use crate::{
    tools::notepad::{
        NotepadTool, OpenNote, Undo, View,
        domain::{
            copied_text::CopiedText,
            default_styles::TitleLooks,
            editing::{Editing, Selection},
            markdown::{
                note_format::Note,
                source::{Problem, Source, SourceFormat},
            },
            notes::{note_index::NoteId, outside_file::FileFormat},
            search::Found,
            shortcuts::HeldKey,
            text::note_text::Place,
        },
        texts::Texts,
        ui::note_editor::{EditorOptions, NoteEditor, NoteRequest},
    },
    ui::components::messages::message,
};

/// RG-465 : une erreur affichée est revue dès que j'arrête de taper, en secondes.
const PAUSE: f64 = 0.3;

pub struct SourceView {
    format: SourceFormat,
    editing: Editing,
    editor: NoteEditor,
    /// Le source de la note telle qu'elle est mise en forme. Rien si elle s'est ouverte avec une erreur :
    /// elle n'a alors pas de mise en forme fidèle.
    applied: Option<Source>,
    /// RG-465 : ce qui empêche de revenir, et la version du source où il a été trouvé.
    problem: Option<Problem>,
    checked_revision: u64,
    /// La dernière version vue, et son heure.
    seen: (u64, f64),
    /// RG-466 : la version de la note au retour. Changée depuis, ce source ne vaut plus rien.
    left_at: Option<u64>,
}

impl SourceView {
    fn new(source: Source) -> Self {
        Self {
            format: source.format,
            editing: Editing::of_block(source.lines.clone()),
            editor: NoteEditor::numbered(0),
            applied: Some(source),
            problem: None,
            checked_revision: 0,
            seen: (0, 0.0),
            left_at: None,
        }
    }

    /// RG-469
    fn broken(source: Source, problem: Problem) -> Self {
        Self {
            applied: None,
            problem: Some(problem),
            ..Self::new(source)
        }
    }

    pub(in crate::tools::notepad::ui) fn editing(&self) -> &Editing {
        &self.editing
    }

    pub(in crate::tools::notepad::ui) fn forget_undo(&mut self) {
        self.editing.forget_undo();
    }

    /// Ce qui y est écrit. Les lignes sont partagées, pas recopiées.
    pub fn source(&self) -> Source {
        Source {
            format: self.format,
            lines: self.editing.text().lines().clone(),
        }
    }

    /// RG-468 : la partie sélectionnée.
    pub fn selection(&self) -> Option<Source> {
        let is_empty = self.editing.selection().is_empty();
        (!is_empty).then(|| Source {
            format: self.format,
            lines: self.editing.selected_lines(),
        })
    }

    #[cfg(test)]
    pub fn source_cursor(&self) -> Place {
        self.editing.selection().cursor
    }

    /// RG-465 : le message suit ce que je corrige.
    fn follow_problem(&mut self, ctx: &Context) {
        let revision = self.editing.revision();
        if self.problem.is_none() || self.checked_revision == revision {
            return;
        }
        let now = ctx.input(|input| input.time);
        if self.seen.0 != revision {
            self.seen = (revision, now);
        }
        let left = self.seen.1 + PAUSE - now;
        if left > 0.0 {
            return ctx.request_repaint_after(Duration::from_secs_f64(left));
        }
        self.checked_revision = revision;
        self.problem = self.source().read().1;
    }

    /// RG-465 : un clic sur le message mène à la ligne.
    pub fn show_problem(&mut self, ui: &mut Ui, texts: &Texts) {
        self.follow_problem(ui.ctx());
        let Some(problem) = self.problem else { return };
        if message::error_link(ui, &texts.source_problem(problem)) {
            let place = self.editing.text().nearest(Place::new(problem.line, 0));
            self.editing.select(Selection::at(place));
            self.editor.show_cursor();
        }
    }

    #[expect(clippy::too_many_arguments, reason = "la note, et ce qui l'entoure")]
    pub fn show(
        &mut self,
        ui: &mut Ui,
        area: Rect,
        copied: &mut CopiedText,
        texts: &Texts,
        size_limit: Option<usize>,
        found: &[Found],
        zoom: u16,
    ) -> Option<NoteRequest> {
        let options = EditorOptions {
            move_key: HeldKey::Off,
            converts_markdown: false,
            size_limit,
            found,
            marked_line: self.problem.map(|problem| problem.line),
            zoom,
            titles: TitleLooks::default(),
        };
        self.editor
            .show(ui, area, &mut self.editing, copied, texts, options)
    }

    /// RG-353 : seule la note affichée est mise en page.
    pub fn rest(&mut self) {
        self.editor = NoteEditor::numbered(self.editor.top_line());
    }
}

impl View {
    /// Ce qui est à l'écran : le source, ou la note. Pas une méthode de `OpenNote`, qui serait alors
    /// empruntée en entier.
    pub(in crate::tools::notepad::ui) fn editing<'a>(&'a self, note: &'a Editing) -> &'a Editing {
        match self {
            Self::Source(source) => &source.editing,
            _ => note,
        }
    }

    pub(in crate::tools::notepad::ui) fn editing_mut<'a>(
        &'a mut self,
        note: &'a mut Editing,
    ) -> &'a mut Editing {
        match self {
            Self::Source(source) => &mut source.editing,
            _ => note,
        }
    }

    pub(in crate::tools::notepad::ui) fn editor_mut<'a>(
        &'a mut self,
        note: &'a mut NoteEditor,
    ) -> &'a mut NoteEditor {
        match self {
            Self::Source(source) => &mut source.editor,
            _ => note,
        }
    }

    pub(in crate::tools::notepad::ui) fn is_source(&self) -> bool {
        matches!(self, Self::Source(_))
    }
}

impl OpenNote {
    pub(in crate::tools::notepad::ui) fn shown_editing(&self) -> &Editing {
        self.view.editing(&self.editing)
    }

    /// Change à chaque modification de la note, ou de son source.
    pub(in crate::tools::notepad::ui) fn revision(&self) -> [u64; 2] {
        let source = match &self.view {
            View::Source(source) => source.editing.revision(),
            _ => 0,
        };
        [self.editing.revision(), source]
    }

    /// Le texte en mémoire, source compris.
    pub(in crate::tools::notepad::ui) fn bytes(&self) -> usize {
        let source = match &self.view {
            View::Source(source) => Some(source),
            _ => self.last_source.as_ref(),
        };
        let source = source.map_or(0, |source| source.editing.text().bytes());
        self.editing.text().bytes() + source
    }

    pub(in crate::tools::notepad::ui) fn take_focus(&mut self) {
        self.view.editor_mut(&mut self.editor).take_focus();
    }

    /// RG-469 : ce fichier contient un source avec une erreur. Celui d'un `.md` n'en a jamais, mais une copie
    /// de secours garde son texte exact.
    pub(in crate::tools::notepad::ui) fn open_source(&mut self, source: Option<Source>) {
        let Some(source) = source else { return };
        if source.format == SourceFormat::Markdown {
            self.editing.set_file_text(source.text().into());
        } else if let Some(problem) = source.read().1 {
            self.view = View::Source(Box::new(SourceView::broken(source, problem)));
        }
    }

    /// RG-352 : une nouvelle note au contenu de celle-ci, telle que je la vois.
    pub(in crate::tools::notepad::ui) fn copy(&self, id: NoteId) -> Self {
        let View::Source(view) = &self.view else {
            let lines = self.editing.text().lines().clone();
            return Self::new(id, self.as_note(lines));
        };
        let source = view.source();
        let (lines, problem) = source.read();
        Self::of(
            id,
            Note {
                lines,
                source: problem.map(|_| source),
                ..Note::default()
            },
        )
    }

    /// Une note qui n'a pas encore de fichier.
    pub(in crate::tools::notepad::ui) fn of(id: NoteId, note: Note) -> Self {
        let mut open = Self::new(id, note.lines);
        open.open_source(note.source);
        open
    }

    /// RG-465, RG-466 : revient à la mise en forme. Rend faux si une erreur l'empêche.
    pub(in crate::tools::notepad::ui) fn leave_source(&mut self) -> bool {
        let View::Source(view) = &mut self.view else {
            return true;
        };
        let source = view.source();
        let applied = view.applied.as_ref();
        // RG-467 : voir sans rien changer ne modifie pas la note.
        if !applied.is_some_and(|applied| applied.has_same_text(&source)) {
            let (lines, problem) = source.read();
            view.problem = problem;
            view.checked_revision = view.editing.revision();
            if problem.is_some() {
                return false;
            }
            let texts = applied.filter(|_| source.format == SourceFormat::Markdown);
            let texts = texts.map(|applied| [applied.text(), source.text()].map(Arc::from));
            self.editing.apply_source(lines, texts);
            view.applied = Some(source);
        }
        view.left_at = Some(self.editing.revision());
        if let View::Source(view) = std::mem::replace(&mut self.view, View::Note) {
            self.last_source = Some(view);
        }
        true
    }
}

impl NotepadTool {
    /// RG-462. Rien pour un `.txt`.
    pub(in crate::tools::notepad::ui) fn toggle_source(&mut self, ctx: &Context) {
        // Ce qui a changé jusqu'ici est à enregistrer, et rien de plus (RG-467).
        self.notice_changes(ctx.input(|input| input.time));
        self.link_bubble = None;
        self.picked_day = None;
        let Some(note) = &mut self.note else { return };
        if note.view.is_source() {
            if !note.leave_source() {
                return note.take_focus();
            }
        } else {
            let revision = note.editing.revision();
            let last = note.last_source.take();
            let last = last.filter(|view| view.left_at == Some(revision));
            let new = || {
                let lines = note.editing.text().lines();
                let source = match note.outside {
                    None => Source::of_note(lines),
                    Some(FileFormat::Text) => return None,
                    Some(FileFormat::Markdown) => {
                        let from = note.editing.file_text().map(|text| &**text);
                        self.files.as_ref()?.markdown_source(note.id, lines, from)?
                    }
                };
                Some(Box::new(SourceView::new(source)))
            };
            let Some(view) = last.or_else(new) else {
                return;
            };
            note.view = View::Source(view);
            // Son « Annuler » agirait sur la mise en forme, que je ne vois plus.
            self.undo
                .take_if(|(_, undo)| matches!(undo, Undo::Accordion(_)));
        }
        note.seen_revision = note.revision();
        note.refused_paste = None;
        if let Some(search) = &mut note.search {
            // Les résultats étaient ceux de l'autre vue.
            search.rest();
        }
        note.take_focus();
        ctx.request_repaint();
    }
}
