//! Ce que je demande dans la page, et son effet.

use chrono::{Days, NaiveDate};
use eframe::egui::Ui;

use super::{
    enlarged_block::EnlargedBlock, formatting_bar, link_bubble::LinkBubble,
    note_actions::NoteAction, note_editor::NoteRequest, task_view::TaskView,
};
use crate::{
    core::code_colors::CodeLanguage,
    tools::notepad::{
        NotepadTool, Undo, View,
        domain::{
            line_kind::LineKind,
            note_files::Access,
            shortcuts::Shortcut,
            style::{Formatting, Highlight, TextColor},
        },
        texts::Texts,
    },
    ui::components::brief_message::BriefMessage,
};

/// RG-361, RG-386 : le temps de lire le message et de cliquer.
pub const UNDO_DURATION: f64 = 6.0;

pub enum Action {
    /// Met la mise en forme, ou l'enlève si elle y est déjà.
    Toggle(Formatting),
    Put(Formatting),
    /// RG-388 : le bouton refera ce choix.
    ChooseColor(TextColor),
    ChooseHighlight(Highlight),
    /// RG-340, RG-380
    OpenToday,
    OpenYesterday,
    OpenTomorrow,
    PickDay,
    OpenDay(NaiveDate),
    /// RG-382, RG-409
    AddAccordion,
    ToggleKind(LineKind),
    ToggleCodeBlock,
    /// RG-425
    ChooseLanguage(CodeLanguage),
    /// RG-422 : ouvre la bulle, ou la ferme.
    OpenLink,
    /// RG-462
    ToggleSource,
    /// RG-426
    Search,
    /// RG-366 : la note affichée.
    Export,
    /// RG-373, RG-375
    ShowTasks,
    ShowNote,
    GoToTask(usize),
    /// RG-344 à RG-346, RG-386 : un clic dans la note.
    Note(NoteRequest),
    /// RG-350 à RG-352 : la liste, les onglets et la corbeille.
    Notes(NoteAction),
    /// RG-451, RG-456
    Save,
    /// RG-358
    KeepMine,
    TakeFile,
}

impl NotepadTool {
    /// RG-370 : l'effet d'un raccourci. Un menu est ouvert par la barre elle-même.
    pub(in crate::tools::notepad) fn shortcut_action(&self, shortcut: Shortcut) -> Option<Action> {
        Some(match shortcut {
            Shortcut::Today => Action::OpenToday,
            Shortcut::Color => Action::Toggle(Formatting::Color(Some(self.settings.last_color))),
            Shortcut::Highlight => {
                Action::Toggle(Formatting::Highlight(Some(self.settings.last_highlight)))
            }
            Shortcut::Accordion => Action::AddAccordion,
            Shortcut::Task => Action::ToggleKind(LineKind::TASK),
            Shortcut::Bullet => Action::ToggleKind(LineKind::Bullet),
            Shortcut::Quote => Action::ToggleKind(LineKind::Quote),
            Shortcut::CodeBlock => Action::ToggleCodeBlock,
            Shortcut::Link => Action::OpenLink,
            Shortcut::Search => Action::Search,
            Shortcut::Export => Action::Export,
            Shortcut::TasksLeft => Action::ShowTasks,
            Shortcut::NewNote => Action::Notes(NoteAction::New),
            _ => Action::Toggle(formatting_bar::formatting(shortcut)?),
        })
    }

    pub(in crate::tools::notepad) fn act(&mut self, ui: &Ui, action: Action, texts: &Texts) {
        // RG-416
        if matches!(action, Action::OpenToday) && self.has_no_note() {
            self.create_note(ui.ctx(), texts.journal.clone());
        }
        match &action {
            Action::Notes(action) => {
                return self.act_on_notes(ui.ctx(), action.clone(), texts);
            }
            Action::Save => return self.save_shown_note(ui.ctx()),
            Action::KeepMine => return self.keep_mine(ui.ctx()),
            Action::TakeFile => return self.take_file(ui.ctx()),
            Action::ChooseColor(color) => self.settings.last_color = *color,
            Action::ChooseHighlight(highlight) => self.settings.last_highlight = *highlight,
            Action::ChooseLanguage(language) => self.settings.last_language = *language,
            Action::Note(NoteRequest::LanguageChosen(language)) => {
                self.settings.last_language = *language;
                return;
            }
            Action::Note(NoteRequest::IndentChosen(indent)) => {
                self.settings.last_indent = *indent;
                return;
            }
            Action::Note(NoteRequest::JsonIncorrect(line)) => {
                let text = texts.json_incorrect(*line);
                self.message = Some(BriefMessage::error(ui.ctx(), &text));
                return;
            }
            Action::Note(NoteRequest::CodeCopied) => {
                self.message = Some(BriefMessage::new(ui.ctx(), &texts.code_copied));
                return;
            }
            Action::Note(NoteRequest::LinkCopied) => {
                self.message = Some(BriefMessage::new(ui.ctx(), &texts.link_copied));
                return;
            }
            Action::Note(NoteRequest::PasteRefused) => {
                if let Some(note) = &mut self.note {
                    note.refused_paste = Some(note.shown_editing().revision());
                }
                return;
            }
            Action::OpenLink => return self.toggle_link(),
            Action::ToggleSource => return self.toggle_source(ui.ctx()),
            Action::Search => return self.open_search(),
            Action::Export => {
                if let Some(id) = self.note.as_ref().map(|note| note.id) {
                    self.ask_to_export(id, Access::Usual);
                }
                return;
            }
            _ => {}
        }
        let today = (self.today)();
        let Some(note) = &mut self.note else { return };
        let editing = &mut note.editing;
        // Ce qui ne fait que mettre en forme laisse la note là où elle est.
        let mut moves_cursor = true;
        let mut day = None;
        match action {
            Action::Toggle(formatting) => {
                editing.toggle(formatting);
                moves_cursor = false;
            }
            Action::Put(formatting) => {
                editing.put(formatting);
                moves_cursor = false;
            }
            Action::ChooseColor(color) => {
                editing.put(Formatting::Color(Some(color)));
                moves_cursor = false;
            }
            Action::ChooseHighlight(highlight) => {
                editing.put(Formatting::Highlight(Some(highlight)));
                moves_cursor = false;
            }
            Action::OpenToday => day = Some(today),
            Action::OpenYesterday => day = today.checked_sub_days(Days::new(1)),
            Action::OpenTomorrow => day = today.checked_add_days(Days::new(1)),
            Action::OpenDay(picked) => day = Some(picked),
            Action::PickDay => {
                self.picked_day = Some(today);
                moves_cursor = false;
            }
            Action::AddAccordion => editing.add_accordion(),
            Action::ToggleKind(kind) => editing.toggle_kind(&kind),
            Action::ToggleCodeBlock => editing.toggle_code_block(self.settings.last_language),
            Action::ChooseLanguage(language) => editing.choose_language(language),
            Action::ShowTasks => {
                note.view = View::Tasks(TaskView::default());
                return;
            }
            Action::ShowNote => {
                // RG-345, RG-375 : la note est restée là où elle était.
                note.view = View::Note;
                moves_cursor = false;
            }
            Action::GoToTask(line) => {
                note.view = View::Note;
                editing.go_to(line);
            }
            Action::Note(NoteRequest::Enlarge(line)) => {
                note.view = View::Enlarged(Box::new(EnlargedBlock::new(editing, line)));
                return;
            }
            Action::Note(NoteRequest::Removed) => {
                let message = BriefMessage::lasting(ui.ctx(), &texts.removed, UNDO_DURATION);
                self.undo = Some((message, Undo::Accordion(editing.revision())));
                return;
            }
            // Déjà traités plus haut.
            Action::Note(
                NoteRequest::CodeCopied
                | NoteRequest::LinkCopied
                | NoteRequest::PasteRefused
                | NoteRequest::LanguageChosen(_)
                | NoteRequest::IndentChosen(_)
                | NoteRequest::JsonIncorrect(_),
            )
            | Action::OpenLink
            | Action::ToggleSource
            | Action::Search
            | Action::Export
            | Action::Notes(_)
            | Action::Save
            | Action::KeepMine
            | Action::TakeFile => return,
        }
        if let Some(day) = day {
            self.picked_day = None;
            editing.open_day(day, today, &texts.day_title(day));
        }
        if moves_cursor {
            note.editor.show_cursor();
        } else {
            note.take_focus();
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
