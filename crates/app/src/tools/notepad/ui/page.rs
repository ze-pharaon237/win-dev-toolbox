//! La page de l'outil : le panneau des notes, les onglets, puis la barre, la note et la barre du bas. La
//! vue des tâches, un bloc agrandi ou la corbeille peut prendre la place de la note. Elle ne fait que
//! placer les éléments.

use eframe::egui::{Id, Key, Modifiers, Popup, Rect, Ui, UiBuilder, pos2};

use super::{
    actions::{Action, DayAction, FileAction, ViewAction},
    formatting_bar::{
        self, Bar,
        day_picker::{self, Picked},
    },
    link_bubble::LinkEnd,
    note_editor::EditorOptions,
    note_messages,
    notes::note_actions::NoteAction,
    search::search_bar::SearchBar,
    state_bar,
};
use crate::{
    tools::notepad::{
        NotepadTool, OpenNote, Undo, View,
        domain::{
            notes::{note_files::ReadProblem, note_list::NoteList},
            shortcuts::Shortcut,
        },
        texts::Texts,
    },
    ui::components::messages::{brief_message::BriefMessage, message},
};

/// RG-566 : en secondes. Personne ne l'attend : il reste plus longtemps qu'un autre message.
const RENAMED_DURATION: f64 = 8.0;

impl NotepadTool {
    pub(in crate::tools::notepad) fn show(&mut self, ui: &mut Ui, texts: &Texts) -> Vec<Action> {
        let mut actions = Vec::new();
        if self.list.is_none() {
            ui.weak(&texts.common().opening);
            return actions;
        }
        let asked = self.take_shortcuts(ui, &mut actions);
        let mut area = ui.available_rect_before_wrap();
        self.follow_drop(ui, area, texts, &mut actions);
        ui.advance_cursor_after_rect(area);
        // RG-350 : masqué, il se rouvre depuis les onglets.
        if !self.panel.is_hidden {
            let [panel, rest] = self
                .panel
                .splitter
                .show(ui, Id::unique("notes_panel"), area);
            // La taille est retenue une fois la souris relâchée.
            let is_released = !ui.input(|input| input.pointer.any_down());
            self.is_index_touched |=
                is_released && self.panel.splitter.size() != self.written_index.panel_size;
            self.show_notes_panel(ui, panel, texts, &mut actions);
            area = rest;
        }
        ui.scope_builder(UiBuilder::new().max_rect(area).id_salt("note"), |ui| {
            self.show_tabs(ui, texts, &mut actions);
            if self.panel.renaming.is_some() {
                // `Échap` ne quitte que le nom en cours de saisie.
                ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape));
            }
            if !self.panel.is_trash_shown {
                self.show_memory_band(ui, texts);
            }
            self.show_drop_refusal(ui, texts);
            if self.has_failed_action {
                message::error(ui, &texts.action_failed);
            }
            if self.encryption.is_refused {
                message::error(ui, &texts.encryption_refused);
            }
            if let Some(problem) = self.encryption.pin_problem {
                message::error(ui, texts.pin_problem(problem));
            }
            if let Some(problem) = self.opens.problem {
                message::error(ui, texts.read_problem(problem, true));
            }
            if self.exports.has_failed {
                message::error(ui, &texts.export_failed);
            }
            if self.panel.is_trash_shown {
                self.show_trash(ui, texts, &mut actions);
            } else if self.note.is_some() {
                self.show_note_and_bars(ui, texts, asked, &mut actions);
            } else {
                self.show_no_note(ui, texts, &mut actions);
            }
        });
        actions
    }

    fn show_no_note(&self, ui: &mut Ui, texts: &Texts, actions: &mut Vec<Action>) {
        let shown = self.list.as_ref().and_then(NoteList::shown);
        if let Some(id) = shown {
            match self.unreadable.get(&id) {
                Some(ReadProblem::Locked) => self.show_locked_note(ui, id, texts, actions),
                // RG-359, RG-417
                Some(problem) => message::error(
                    ui,
                    texts.read_problem(*problem, self.format_of(id).is_some()),
                ),
                None => {
                    ui.weak(&texts.common().opening);
                }
            }
        } else if self.has_no_note() {
            ui.weak(&texts.no_note);
            // RG-416
            formatting_bar::show_today(ui, texts, &self.keys, self.settings.shortcut_key, actions);
        } else {
            ui.weak(&texts.no_tab);
        }
    }

    fn show_note_and_bars(
        &mut self,
        ui: &mut Ui,
        texts: &Texts,
        asked: Option<Shortcut>,
        actions: &mut Vec<Action>,
    ) {
        if self.is_note_shown() {
            self.show_bar(ui, texts, asked, actions);
            // Une fenêtre ouverte par-dessus reçoit `Échap` elle-même.
            ui.add_enabled_ui(!self.has_dialog(), |ui| self.show_search_bar(ui, texts));
        }
        let (Some(note), Some(list)) = (&mut self.note, &self.list) else {
            return;
        };
        let problem = note
            .problem
            .map(|problem| (problem, note.outside.is_some()));
        note_messages::show(ui, texts, problem, &note.keeping, actions);
        if note.refused_paste == Some(note.shown_editing().revision())
            && let Some(limit) = self.settings.size_limit.megabytes()
        {
            message::error(ui, &texts.paste_refused(limit));
        }
        if let View::Enlarged(block) = &mut note.view {
            block.show_header(ui, texts, actions);
        }
        if let View::Source(source) = &mut note.view {
            source.show_problem(ui, texts);
        }

        let area = ui.available_rect_before_wrap();
        ui.advance_cursor_after_rect(area);
        let bottom = Rect::from_min_max(
            pos2(area.left(), area.bottom() - state_bar::HEIGHT),
            area.max,
        );
        let spacing = ui.spacing().item_spacing.y;
        let field = Rect::from_min_max(area.min, pos2(area.right(), bottom.top() - spacing));
        let name = list.name(note.id);
        let OpenNote {
            editing,
            editor,
            search,
            ..
        } = note;
        let size_limit = self.settings.size_limit.bytes();
        let short_block = self.settings.short_block.lines();
        editing.set_short_block(short_block.unwrap_or(usize::MAX));
        editing.set_new_indent(self.settings.last_indent);
        let copied = &mut self.copied;
        match &mut note.view {
            View::Note => {
                let options = EditorOptions {
                    move_key: self.settings.move_key,
                    converts_markdown: self.settings.converts_markdown,
                    size_limit,
                    found: search.as_ref().map_or(&[], SearchBar::found),
                    marked_line: None,
                };
                let request = editor.show(ui, field, editing, copied, texts, options);
                actions.extend(request.map(Action::Note));
            }
            View::Tasks(view) => {
                let mut ui = ui.new_child(UiBuilder::new().max_rect(field));
                view.show(&mut ui, texts, name, editing, actions);
            }
            View::Source(source) => {
                let found = search.as_ref().map_or(&[][..], SearchBar::found);
                let request = source.show(ui, field, copied, texts, size_limit, found);
                actions.extend(request.map(Action::Note));
            }
            View::Enlarged(block) => {
                let request = block.show(ui, field, editing, copied, texts, size_limit);
                actions.extend(request.map(Action::Note));
            }
        }
        let is_help_shown = self.keys.is_shown();
        ui.scope_builder(UiBuilder::new().max_rect(bottom), |ui| {
            let characters = note.shown_editing().text().characters();
            let help = is_help_shown.then(|| texts.held_key_help(self.settings.shortcut_key));
            state_bar::show(ui, texts, &note.keeping, help, characters);
        });
    }

    /// Une question est posée au milieu de l'appli.
    pub(super) fn has_dialog(&self) -> bool {
        self.confirmation.is_some()
            || self.unsaved_question.is_some()
            || self.exports.asked.is_some()
            || self.opens.asked.is_some()
    }

    /// Mise en forme, ou dans son source.
    fn is_note_shown(&self) -> bool {
        let view = self.note.as_ref().map(|note| &note.view);
        !self.panel.is_trash_shown && matches!(view, Some(View::Note | View::Source(_)))
    }

    /// RG-370 : rend le menu à ouvrir. « Nouvelle note » agit partout. Hors de la note, « Tâches
    /// restantes » y ramène, et « Aujourd'hui » n'agit que s'il n'y a aucune note (RG-416).
    fn take_shortcuts(&mut self, ui: &Ui, actions: &mut Vec<Action>) -> Option<Shortcut> {
        let mut menu = None;
        let shortcuts = self.keys.take(ui, self.settings.shortcut_key);
        if self.has_dialog() {
            return None;
        }
        if self.keys.is_save_asked() && self.note.is_some() && !self.panel.is_trash_shown {
            actions.push(Action::File(FileAction::Save));
        }
        for shortcut in shortcuts {
            if shortcut == Shortcut::NewNote {
                actions.push(Action::Notes(NoteAction::New));
            } else if shortcut == Shortcut::Link && self.link_bubble.is_some() {
                self.close_link(true);
            } else if self.is_note_shown() {
                // RG-446, RG-463 : un bouton grisé n'a pas de raccourci.
                let note = self.note.as_ref();
                let is_source = note.is_some_and(|note| note.view.is_source());
                let outside = note.and_then(|note| note.outside);
                if !formatting_bar::allows(outside, is_source, shortcut) {
                    continue;
                }
                self.close_link(false);
                match self.shortcut_action(shortcut) {
                    Some(action) => {
                        // RG-389 : un autre bouton referme le menu ouvert.
                        self.picked_day = None;
                        Popup::close_all(ui.ctx());
                        actions.push(action);
                    }
                    None => menu = Some(shortcut),
                }
            } else if shortcut == Shortcut::TasksLeft
                && self.note.is_some()
                && !self.panel.is_trash_shown
            {
                actions.push(Action::View(ViewAction::ShowNote));
            } else if shortcut == Shortcut::Today
                && self.has_no_note()
                && !self.panel.is_trash_shown
            {
                actions.push(Action::Day(DayAction::Today));
            }
        }
        menu
    }

    fn show_bar(
        &mut self,
        ui: &mut Ui,
        texts: &Texts,
        asked: Option<Shortcut>,
        actions: &mut Vec<Action>,
    ) {
        let today = (self.today)();
        let Some(note) = &mut self.note else { return };
        let bar = Bar {
            texts,
            settings: &self.settings,
            keys: &self.keys,
            here: note.editing.style_here(),
            kind: note.editing.kind_here(),
            language: note.editing.language(note.editing.selection().start().line),
            outside: note.outside,
            is_source: note.view.is_source(),
            asked,
        };
        // RG-389 : même refermé dans cette image, par `Échap` par exemple.
        let was_open = Popup::is_any_open(ui.ctx()) || self.picked_day.is_some();
        let anchors = formatting_bar::show(ui, bar, actions);
        if let Some(day) = &mut self.picked_day {
            match day_picker::show(ui, &anchors.day_menu, texts, day, today) {
                Some(Picked::Day(day)) => actions.push(Action::Day(DayAction::Open(day))),
                Some(Picked::Closed) => self.picked_day = None,
                None => {}
            }
        }
        // RG-389 : le clavier reste à la note, sinon les flèches iraient d'un bouton à l'autre.
        if was_open || Popup::is_any_open(ui.ctx()) {
            note.take_focus();
        }
        let bubble = self.link_bubble.as_mut();
        match bubble.and_then(|bubble| bubble.show(ui, &anchors.link, texts)) {
            Some(LinkEnd::Put { text, address }) => {
                note.editing.put_link(&text, &address);
                note.editor.show_cursor();
                self.close_link(false);
            }
            Some(LinkEnd::Removed) => {
                note.editing.remove_link();
                note.take_focus();
                self.close_link(false);
            }
            Some(LinkEnd::Closed(is_cancelled)) => self.close_link(is_cancelled),
            None => {}
        }
    }

    /// RG-346, RG-361, RG-386 : les messages qui s'effacent tout seuls.
    pub(in crate::tools::notepad) fn show_messages(&mut self, ui: &Ui, texts: &Texts) {
        let ctx = ui.ctx();
        if let Some(name) = self.exports.written.take() {
            self.message = Some(BriefMessage::new(ctx, &texts.exported(&name)));
        }
        if std::mem::take(&mut self.has_renamed_files) {
            let message = BriefMessage::lasting(ctx, &texts.files_renamed, RENAMED_DURATION);
            self.message = Some(message);
        }
        self.message.take_if(|message| !message.show(ctx));
        self.show_undo(ui, texts);
        self.forget_removals();
    }

    fn show_undo(&mut self, ui: &Ui, texts: &Texts) {
        let ctx = ui.ctx();
        let Some((message, undo)) = &self.undo else {
            return;
        };
        // Après un autre changement, « Annuler » déferait autre chose.
        let is_current = match (undo, &self.note) {
            (Undo::Accordion(revision), Some(note)) => note.editing.revision() == *revision,
            (Undo::Accordion(_), None) => false,
            (Undo::Note(_), _) => true,
        };
        let is_clicked = match message.show_with_button(ctx, &texts.undo) {
            Some(is_clicked) if is_current => is_clicked,
            _ => {
                self.undo = None;
                return;
            }
        };
        if !is_clicked {
            return;
        }
        match self.undo.take() {
            Some((_, Undo::Note(id))) => self.undo_removal(ctx, id),
            Some((_, Undo::Accordion(_))) => {
                if let Some(note) = &mut self.note {
                    note.editing.undo();
                    note.editor.show_cursor();
                }
            }
            None => {}
        }
    }
}
