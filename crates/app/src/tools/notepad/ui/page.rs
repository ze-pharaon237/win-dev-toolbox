//! La page de l'outil : la barre du haut, le panneau des notes, puis la note et la barre du bas. La
//! vue des tâches, un bloc agrandi ou la corbeille peut prendre la place de la note. Elle ne fait que
//! placer les éléments.

use eframe::egui::{Id, Key, Modifiers, Popup, Rect, Ui, UiBuilder, pos2};

use super::{
    actions::{Action, DayAction, FileAction, ViewAction},
    formatting_bar,
    note_editor::EditorOptions,
    note_messages,
    notes::note_actions::NoteAction,
    search::search_bar::SearchBar,
    state_bar,
};
use crate::{
    core::zoom,
    tools::notepad::{
        NotepadTool, OpenNote, PasteRefusal, Undo, View,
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
        let top = ui.scope_builder(UiBuilder::new().max_rect(area).id_salt("top"), |ui| {
            self.show_top_bar(ui, texts, asked, &mut actions);
        });
        area.min.y = top.response.rect.bottom() + ui.spacing().item_spacing.y;
        if !self.panel.is_hidden {
            let [panel, rest] = self
                .panel
                .splitter
                .show(ui, Id::unique("notes_panel"), area);
            // La taille est retenue une fois la souris relâchée.
            let is_released = !ui.input(|input| input.pointer.any_down());
            self.is_index_touched |=
                is_released && self.panel.splitter.size() != self.written_index.panel_width;
            self.show_notes_panel(ui, panel, texts, &mut actions);
            area = rest;
        }
        ui.scope_builder(UiBuilder::new().max_rect(area).id_salt("note"), |ui| {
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
            if let Some((method, problem)) = self.encryption.identity_problem {
                message::error(ui, &texts.identity_problem(method, problem));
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
                self.show_note_and_bars(ui, texts, &mut actions);
            } else {
                self.show_no_note(ui, texts, &mut actions);
            }
        });
        self.join_shown_note(ui, area.left());
        actions
    }

    fn show_no_note(&self, ui: &mut Ui, texts: &Texts, actions: &mut Vec<Action>) {
        let shown = self.list.as_ref().and_then(NoteList::shown);
        if let Some(id) = shown {
            match self.unreadable.get(&id) {
                Some(ReadProblem::Locked(method)) => {
                    self.show_locked_note(ui, id, *method, texts, actions);
                }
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

    fn show_note_and_bars(&mut self, ui: &mut Ui, texts: &Texts, actions: &mut Vec<Action>) {
        let Some(note) = &mut self.note else { return };
        let problem = note
            .problem
            .map(|problem| (problem, note.outside.is_some()));
        note_messages::show(ui, texts, problem, &note.keeping, actions);
        let limit = self.settings.size_limit.megabytes();
        let revision = note.shown_editing().revision();
        match note.refused_paste.filter(|refused| refused.0 == revision) {
            Some((_, PasteRefusal::TooLarge)) => {
                if let Some(limit) = limit {
                    message::error(ui, &texts.paste_refused(limit));
                }
            }
            Some((_, PasteRefusal::Format(problem))) => {
                message::error(ui, &texts.pasted_as_is(problem));
            }
            None => {}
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
        if self.is_note_shown() {
            // Avant la note : `Échap` et `Entrée` sont d'abord pour la recherche.
            self.show_search_bar(ui, texts, field);
        }
        let (Some(note), Some(list)) = (&mut self.note, &self.list) else {
            return;
        };
        let name = list.name(note.id);
        let OpenNote {
            editing,
            editor,
            search,
            ..
        } = note;
        let size_limit = self.settings.size_limit.bytes();
        editing.set_short_block(self.settings.short_block);
        editing.set_new_indent(self.settings.last_indent);
        editing.set_default_styles(self.settings.default_styles);
        let zoom = self.settings.zoom;
        let copied = &mut self.copied;
        match &mut note.view {
            View::Note => {
                let options = EditorOptions {
                    move_key: self.settings.move_key,
                    converts_markdown: self.settings.converts_markdown,
                    size_limit,
                    found: search.as_ref().map_or(&[], SearchBar::found),
                    marked_line: None,
                    zoom,
                    titles: self.settings.titles,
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
                let request = source.show(ui, field, copied, texts, size_limit, found, zoom);
                actions.extend(request.map(Action::Note));
            }
            View::Enlarged(block) => {
                let request =
                    block.show(ui, field, editing, copied, texts, size_limit, zoom, actions);
                actions.extend(request.map(Action::Note));
            }
        }
        let is_help_shown = self.keys.is_shown();
        // Sans lui réserver de place : si elle dépassait, toute la page défilerait.
        let mut ui = ui.new_child(UiBuilder::new().max_rect(bottom));
        // RG-586 : la vue des tâches n'a pas de sélection à l'écran.
        let shown = match &note.view {
            View::Tasks(_) => None,
            View::Enlarged(block) => Some(block.editing()),
            view => Some(view.editing(&note.editing)),
        };
        let selected = shown.and_then(|editing| note.selected.get(ui.ctx(), editing));
        let characters = note.shown_editing().text().characters();
        let characters = match selected {
            Some(selected) => texts.selected(selected, characters),
            None => texts.characters(characters),
        };
        let help = is_help_shown.then(|| texts.held_key_help(self.settings.shortcut_key));
        let name = self.panel.is_hidden.then_some(name);
        let zoom = self.settings.zoom;
        if state_bar::show(&mut ui, texts, &note.keeping, name, help, characters, zoom) {
            self.settings.zoom = zoom::PLAIN;
        }
    }

    /// Une question est posée au milieu de l'appli.
    pub(super) fn has_dialog(&self) -> bool {
        self.confirmation.is_some()
            || self.unsaved_question.is_some()
            || self.exports.asked.is_some()
            || self.days_question.is_some()
            || self.opens.asked.is_some()
            || self.encryption.method_choice.is_some()
            || self.encryption.other_method.is_some()
    }

    /// Mise en forme, ou dans son source.
    pub(super) fn is_note_shown(&self) -> bool {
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
