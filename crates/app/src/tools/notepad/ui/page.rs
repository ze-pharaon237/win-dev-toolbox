//! La page de l'outil : le panneau des notes, les onglets, puis la barre, la note et la barre du bas. La
//! vue des tâches, un bloc agrandi ou la corbeille peut prendre la place de la note. Elle ne fait que
//! placer les éléments.

use eframe::egui::{Id, Key, Modifiers, Popup, Rect, Ui, UiBuilder, pos2};

use super::{
    actions::Action,
    day_picker::{self, Picked},
    formatting_bar::{self, Bar},
    note_actions::NoteAction,
    note_messages, state_bar,
};
use crate::{
    tools::notepad::{
        NotepadTool, OpenNote, Undo, View,
        domain::{note_list::NoteList, shortcuts::Shortcut},
        texts::Texts,
    },
    ui::components::message,
};

impl NotepadTool {
    pub(in crate::tools::notepad) fn show(&mut self, ui: &mut Ui, texts: &Texts) -> Vec<Action> {
        let mut actions = Vec::new();
        if self.list.is_none() {
            ui.weak(&texts.opening);
            return actions;
        }
        let asked = self.take_shortcuts(ui, &mut actions);
        let mut area = ui.available_rect_before_wrap();
        ui.advance_cursor_after_rect(area);
        // RG-350 : masqué, il se rouvre depuis les onglets.
        if !self.is_panel_hidden {
            let [panel, rest] = self.panel.show(ui, Id::unique("notes_panel"), area);
            // La taille est retenue une fois la souris relâchée.
            let is_released = !ui.input(|input| input.pointer.any_down());
            self.is_index_touched |=
                is_released && self.panel.size() != self.written_index.panel_size;
            self.show_notes_panel(ui, panel, texts, &mut actions);
            area = rest;
        }
        ui.scope_builder(UiBuilder::new().max_rect(area).id_salt("note"), |ui| {
            self.show_tabs(ui, texts, &mut actions);
            if self.renaming.is_some() {
                // `Échap` ne quitte que le nom en cours de saisie.
                ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape));
            }
            if self.has_failed_action {
                message::error(ui, &texts.action_failed);
            }
            if self.is_trash_shown {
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
                // RG-359, RG-417
                Some(problem) => message::error(ui, texts.read_problem(*problem)),
                None => {
                    ui.weak(&texts.opening);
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
        }
        let (Some(note), Some(list)) = (&mut self.note, &self.list) else {
            return;
        };
        note_messages::show(ui, texts, note.problem, &note.keeping, actions);
        if let View::Enlarged(block) = &mut note.view {
            block.show_header(ui, texts, actions);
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
            editing, editor, ..
        } = note;
        let copied = &mut self.copied;
        match &mut note.view {
            View::Note => {
                let move_key = self.settings.move_key;
                let request = editor.show(ui, field, editing, copied, texts, move_key);
                actions.extend(request.map(Action::Note));
            }
            View::Tasks(view) => {
                let mut ui = ui.new_child(UiBuilder::new().max_rect(field));
                view.show(&mut ui, texts, name, editing, actions);
            }
            View::Enlarged(block) => block.show(ui, field, editing, copied, texts),
        }
        let is_help_shown = self.keys.is_shown();
        ui.scope_builder(UiBuilder::new().max_rect(bottom), |ui| {
            let characters = note.editing.text().characters();
            let help = is_help_shown.then(|| texts.held_key_help(self.settings.shortcut_key));
            state_bar::show(ui, texts, note.keeping.state(), help, characters);
        });
    }

    fn is_note_shown(&self) -> bool {
        let view = self.note.as_ref().map(|note| &note.view);
        !self.is_trash_shown && matches!(view, Some(View::Note))
    }

    /// RG-370 : rend le menu à ouvrir. « Nouvelle note » agit partout. Hors de la note, « Tâches
    /// restantes » y ramène, et « Aujourd'hui » n'agit que s'il n'y a aucune note (RG-416).
    fn take_shortcuts(&mut self, ui: &Ui, actions: &mut Vec<Action>) -> Option<Shortcut> {
        let mut menu = None;
        let shortcuts = self.keys.take(ui, self.settings.shortcut_key);
        if self.confirmation.is_some() {
            return None;
        }
        for shortcut in shortcuts {
            if shortcut == Shortcut::NewNote {
                actions.push(Action::Notes(NoteAction::New));
            } else if self.is_note_shown() {
                match self.shortcut_action(shortcut) {
                    Some(action) => {
                        // RG-389 : un autre bouton referme le menu ouvert.
                        self.picked_day = None;
                        Popup::close_all(ui.ctx());
                        actions.push(action);
                    }
                    None => menu = Some(shortcut),
                }
            } else if shortcut == Shortcut::TasksLeft && self.note.is_some() && !self.is_trash_shown
            {
                actions.push(Action::ShowNote);
            } else if shortcut == Shortcut::Today && self.has_no_note() && !self.is_trash_shown {
                actions.push(Action::OpenToday);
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
            asked,
        };
        // RG-389 : même refermé dans cette image, par `Échap` par exemple.
        let was_open = Popup::is_any_open(ui.ctx()) || self.picked_day.is_some();
        let arrow = formatting_bar::show(ui, bar, actions);
        if let Some(day) = &mut self.picked_day {
            match day_picker::show(ui, &arrow, texts, day, today) {
                Some(Picked::Day(day)) => actions.push(Action::OpenDay(day)),
                Some(Picked::Closed) => self.picked_day = None,
                None => {}
            }
        }
        // RG-389 : le clavier reste à la note, sinon les flèches iraient d'un bouton à l'autre.
        if was_open || Popup::is_any_open(ui.ctx()) {
            note.editor.take_focus();
        }
    }

    /// RG-346, RG-361, RG-386 : les messages qui s'effacent tout seuls.
    pub(in crate::tools::notepad) fn show_messages(&mut self, ui: &Ui, texts: &Texts) {
        let ctx = ui.ctx();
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
