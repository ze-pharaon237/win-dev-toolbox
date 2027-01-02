//! Ce que je demande dans la page, et son effet.

use chrono::{Days, NaiveDate};
use eframe::egui::{Context, Ui};

use super::{
    formatting_bar,
    link_bubble::LinkBubble,
    note_editor::NoteRequest,
    notes::note_actions::NoteAction,
    views::{enlarged_block::EnlargedBlock, task_view::TaskView},
};
use crate::{
    core::{
        code_colors::CodeLanguage,
        zoom::{MOST_NOTE, moved},
    },
    tools::notepad::{
        NotepadTool, Undo, View,
        domain::{
            notes::note_files::Access,
            shortcuts::Shortcut,
            text::{
                line_kind::LineKind,
                style::{Formatting, Highlight, TextColor},
            },
        },
        texts::Texts,
    },
    ui::components::messages::brief_message::BriefMessage,
};

/// RG-361, RG-386 : le temps de lire le message et de cliquer.
pub const UNDO_DURATION: f64 = 6.0;

/// Une action, rangée par sorte : chacune n'est traitée qu'à un seul endroit.
pub enum Action {
    Edit(EditAction),
    Day(DayAction),
    View(ViewAction),
    File(FileAction),
    /// RG-344 à RG-346, RG-386 : un clic dans la note.
    Note(NoteRequest),
    /// RG-350 à RG-352 : la liste et la corbeille.
    Notes(NoteAction),
    /// RG-422 : ouvre la bulle, ou la ferme.
    OpenLink,
    /// RG-426
    Search,
}

/// Ce qui change le texte de la note.
pub enum EditAction {
    /// Met la mise en forme, ou l'enlève si elle y est déjà.
    Toggle(Formatting),
    Put(Formatting),
    /// RG-388 : le bouton refera ce choix.
    ChooseColor(TextColor),
    ChooseHighlight(Highlight),
    /// RG-382, RG-409
    AddAccordion,
    ToggleKind(LineKind),
    ToggleCodeBlock,
    /// RG-425
    ChooseLanguage(CodeLanguage),
}

/// RG-340, RG-380 : les jours du journal.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DayAction {
    Today,
    Yesterday,
    Tomorrow,
    /// Ouvre le calendrier.
    Pick,
    Open(NaiveDate),
    /// RG-784 : ouvre la fenêtre « Ranger les jours ».
    Sort,
}

/// Ce qui occupe la place de la note.
pub enum ViewAction {
    /// RG-373, RG-375
    ShowTasks,
    ShowNote,
    GoToTask(usize),
    /// RG-462
    ToggleSource,
}

/// Le fichier de la note affichée.
pub enum FileAction {
    /// RG-451, RG-456
    Save,
    /// RG-358
    KeepMine,
    TakeFile,
    /// RG-366
    Export,
}

impl NotepadTool {
    /// RG-370 : l'effet d'un raccourci. Un menu est ouvert par la barre elle-même.
    pub(in crate::tools::notepad) fn shortcut_action(&self, shortcut: Shortcut) -> Option<Action> {
        Some(match shortcut {
            Shortcut::Today => Action::Day(DayAction::Today),
            Shortcut::Color => Action::Edit(EditAction::Toggle(Formatting::Color(Some(
                self.settings.last_color,
            )))),
            Shortcut::Highlight => Action::Edit(EditAction::Toggle(Formatting::Highlight(Some(
                self.settings.last_highlight,
            )))),
            Shortcut::Accordion => Action::Edit(EditAction::AddAccordion),
            Shortcut::Task => Action::Edit(EditAction::ToggleKind(LineKind::TASK)),
            Shortcut::Bullet => Action::Edit(EditAction::ToggleKind(LineKind::Bullet)),
            Shortcut::Quote => Action::Edit(EditAction::ToggleKind(LineKind::Quote)),
            Shortcut::CodeBlock => Action::Edit(EditAction::ToggleCodeBlock),
            Shortcut::Link => Action::OpenLink,
            Shortcut::Search => Action::Search,
            Shortcut::Export => Action::File(FileAction::Export),
            Shortcut::TasksLeft => Action::View(ViewAction::ShowTasks),
            Shortcut::NewNote => Action::Notes(NoteAction::New),
            _ => Action::Edit(EditAction::Toggle(formatting_bar::formatting(shortcut)?)),
        })
    }

    pub(in crate::tools::notepad) fn act(&mut self, ui: &Ui, action: Action, texts: &Texts) {
        let ctx = ui.ctx();
        match action {
            Action::Edit(action) => self.edit(action),
            Action::Day(action) => self.act_on_days(ctx, action, texts),
            Action::View(action) => self.change_view(ctx, action),
            Action::File(action) => self.act_on_file(ctx, action),
            Action::Note(request) => self.follow_request(ctx, request, texts),
            Action::Notes(action) => self.act_on_notes(ctx, action, texts),
            Action::OpenLink => self.toggle_link(),
            Action::Search => self.open_search(),
        }
    }

    fn edit(&mut self, action: EditAction) {
        let Some(note) = &mut self.note else { return };
        let editing = &mut note.editing;
        match action {
            // Ce qui ne fait que mettre en forme laisse la note là où elle est.
            EditAction::Toggle(formatting) => {
                editing.toggle(formatting);
                return note.take_focus();
            }
            EditAction::Put(formatting) => {
                editing.put(formatting);
                return note.take_focus();
            }
            EditAction::ChooseColor(color) => {
                self.settings.last_color = color;
                editing.put(Formatting::Color(Some(color)));
                return note.take_focus();
            }
            EditAction::ChooseHighlight(highlight) => {
                self.settings.last_highlight = highlight;
                editing.put(Formatting::Highlight(Some(highlight)));
                return note.take_focus();
            }
            EditAction::AddAccordion => editing.add_accordion(),
            EditAction::ToggleKind(kind) => editing.toggle_kind(&kind),
            EditAction::ToggleCodeBlock => editing.toggle_code_block(self.settings.last_language),
            EditAction::ChooseLanguage(language) => {
                self.settings.last_language = language;
                editing.choose_language(language);
            }
        }
        note.editor.show_cursor();
    }

    fn act_on_days(&mut self, ctx: &Context, action: DayAction, texts: &Texts) {
        // RG-416
        if action == DayAction::Today && self.has_no_note() {
            self.create_note(ctx, texts.journal.clone());
        }
        if action == DayAction::Sort {
            return self.ask_to_sort_days();
        }
        let today = (self.today)();
        let Some(note) = &mut self.note else { return };
        let day = match action {
            DayAction::Sort => None,
            DayAction::Today => Some(today),
            DayAction::Yesterday => today.checked_sub_days(Days::new(1)),
            DayAction::Tomorrow => today.checked_add_days(Days::new(1)),
            DayAction::Open(day) => Some(day),
            DayAction::Pick => {
                self.picked_day = Some(today);
                return note.take_focus();
            }
        };
        if let Some(day) = day {
            self.picked_day = None;
            let created = note.editing.open_day(day, &texts.day_title(day));
            note.editor.show_first(created);
        }
        note.editor.show_cursor();
    }

    fn change_view(&mut self, ctx: &Context, action: ViewAction) {
        if let ViewAction::ToggleSource = action {
            return self.toggle_source(ctx);
        }
        let Some(note) = &mut self.note else { return };
        match action {
            ViewAction::ToggleSource => {}
            ViewAction::ShowTasks => note.view = View::Tasks(TaskView::default()),
            ViewAction::ShowNote => {
                // RG-345, RG-375 : la note est restée là où elle était.
                note.view = View::Note;
                note.take_focus();
            }
            ViewAction::GoToTask(line) => {
                note.view = View::Note;
                note.editing.go_to(line);
                note.editor.show_cursor();
            }
        }
    }

    fn act_on_file(&mut self, ctx: &Context, action: FileAction) {
        match action {
            FileAction::Save => self.save_shown_note(ctx),
            FileAction::KeepMine => self.keep_mine(ctx),
            FileAction::TakeFile => self.take_file(ctx),
            FileAction::Export => {
                if let Some(id) = self.note.as_ref().map(|note| note.id) {
                    self.ask_to_export(id, Access::Usual);
                }
            }
        }
    }

    /// Ce que la note vient de faire elle-même, et qui se voit ou se retient en dehors d'elle.
    fn follow_request(&mut self, ctx: &Context, request: NoteRequest, texts: &Texts) {
        match request {
            NoteRequest::LanguageChosen(language) => self.settings.last_language = language,
            NoteRequest::IndentChosen(indent) => self.settings.last_indent = indent,
            NoteRequest::JsonIncorrect(line) => {
                let text = texts.json_incorrect(line);
                self.message = Some(BriefMessage::error(ctx, &text));
            }
            NoteRequest::Zoom(zoom) => {
                self.settings.zoom = moved(self.settings.zoom, zoom, MOST_NOTE);
                ctx.request_repaint();
            }
            NoteRequest::CodeCopied => {
                self.message = Some(BriefMessage::new(ctx, &texts.code_copied));
            }
            NoteRequest::LinkCopied => {
                self.message = Some(BriefMessage::new(ctx, &texts.link_copied));
            }
            NoteRequest::PasteRefused(refusal) => {
                if let Some(note) = &mut self.note {
                    note.refused_paste = Some((note.shown_editing().revision(), refusal));
                }
            }
            NoteRequest::Enlarge(line) => {
                if let Some(note) = &mut self.note {
                    let block = EnlargedBlock::new(&note.editing, line);
                    note.view = View::Enlarged(Box::new(block));
                }
            }
            NoteRequest::Removed => {
                if let Some(note) = &self.note {
                    let message = BriefMessage::lasting(ctx, &texts.removed, UNDO_DURATION);
                    self.undo = Some((message, Undo::Accordion(note.editing.revision())));
                }
            }
        }
    }

    // --- La bulle du lien (RG-422) ---

    fn toggle_link(&mut self) {
        if self.link_bubble.is_some() {
            return self.close_link(true);
        }
        let Some(note) = &mut self.note else { return };
        let before = note.editing.selection();
        if let Some(here) = note.editing.start_link() {
            note.editor.leave_focus();
            self.link_bubble = Some(LinkBubble::new(here, before));
        }
    }

    /// `is_cancelled` : la sélection d'avant revient.
    pub(super) fn close_link(&mut self, is_cancelled: bool) {
        let Some(bubble) = self.link_bubble.take() else {
            return;
        };
        if let Some(note) = self.note.as_mut().filter(|_| is_cancelled) {
            note.editing.select(bubble.before);
            note.take_focus();
        }
    }
}
