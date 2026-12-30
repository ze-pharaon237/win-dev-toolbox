//! La page de l'outil : la barre, la note, puis la barre du bas. La vue des tâches ou un bloc agrandi
//! peut prendre la place de la note. Elle ne fait que placer les éléments.

use eframe::egui::{Popup, Rect, Ui, UiBuilder, pos2};

use super::{
    actions::Action,
    day_picker::{self, Picked},
    formatting_bar::{self, Bar},
    note_messages, state_bar,
};
use crate::tools::notepad::{
    NotepadTool, OpenNote, View, domain::shortcuts::Shortcut, texts::Texts,
};

impl NotepadTool {
    pub(in crate::tools::notepad) fn show(&mut self, ui: &mut Ui, texts: &Texts) -> Vec<Action> {
        let mut actions = Vec::new();
        if self.note.is_none() {
            ui.weak(&texts.opening);
            return actions;
        }
        let asked = self.take_shortcuts(ui, &mut actions);
        if self.is_note_shown() {
            self.show_bar(ui, texts, asked, &mut actions);
        }
        let Some(note) = &mut self.note else {
            return actions;
        };
        note_messages::show(ui, texts, note.problem, &note.keeping, &mut actions);
        if let View::Enlarged(block) = &mut note.view {
            block.show_header(ui, texts, &mut actions);
        }

        let area = ui.available_rect_before_wrap();
        ui.advance_cursor_after_rect(area);
        let bottom = Rect::from_min_max(
            pos2(area.left(), area.bottom() - state_bar::HEIGHT),
            area.max,
        );
        let spacing = ui.spacing().item_spacing.y;
        let field = Rect::from_min_max(area.min, pos2(area.right(), bottom.top() - spacing));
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
                view.show(&mut ui, texts, &note.name, editing, &mut actions);
            }
            View::Enlarged(block) => block.show(ui, field, editing, copied, texts),
        }
        let is_help_shown = self.keys.is_shown();
        ui.scope_builder(UiBuilder::new().max_rect(bottom), |ui| {
            let characters = note.editing.text().characters();
            let help = is_help_shown.then(|| texts.held_key_help(self.settings.shortcut_key));
            state_bar::show(ui, texts, note.keeping.state(), help, characters);
        });
        actions
    }

    fn is_note_shown(&self) -> bool {
        let view = self.note.as_ref().map(|note| &note.view);
        matches!(view, Some(View::Note))
    }

    /// RG-370 : rend le menu à ouvrir. Hors de la note, seul « Tâches restantes » agit.
    fn take_shortcuts(&mut self, ui: &Ui, actions: &mut Vec<Action>) -> Option<Shortcut> {
        let mut menu = None;
        for shortcut in self.keys.take(ui, self.settings.shortcut_key) {
            if self.is_note_shown() {
                match self.shortcut_action(shortcut) {
                    Some(action) => {
                        // RG-389 : un autre bouton referme le menu ouvert.
                        self.picked_day = None;
                        Popup::close_all(ui.ctx());
                        actions.push(action);
                    }
                    None => menu = Some(shortcut),
                }
            } else if shortcut == Shortcut::TasksLeft {
                actions.push(Action::ShowNote);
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
            tasks_left: note.tasks_left.get(&note.editing),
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

    /// RG-346, RG-386 : les messages qui s'effacent tout seuls.
    pub(in crate::tools::notepad) fn show_messages(&mut self, ui: &Ui, texts: &Texts) {
        let ctx = ui.ctx();
        self.message.take_if(|message| !message.show(ctx));
        let Some(note) = &mut self.note else { return };
        let Some((message, revision)) = &self.removed else {
            return;
        };
        // Après un autre changement, « Annuler » déferait autre chose.
        let is_current = note.editing.revision() == *revision;
        match message.show_with_button(ctx, &texts.undo) {
            Some(is_clicked) if is_current => {
                if is_clicked {
                    note.editing.undo();
                    note.editor.show_cursor();
                    self.removed = None;
                }
            }
            _ => self.removed = None,
        }
    }
}
