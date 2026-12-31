//! Le clavier dans un champ modifiable (RG-632).

use eframe::egui::{Event, EventFilter, ImeEvent, Key, Modifiers, Ui, accesskit, vec2};

use super::{
    Options, TextField,
    history::Way,
    rows::Widths,
    selection::{self, Reach, Selection},
};

impl TextField {
    /// Rend vrai si le texte a changé. `view` : la hauteur du champ.
    pub(super) fn handle_keyboard(
        &mut self,
        ui: &Ui,
        options: &Options<'_>,
        widths: &mut Widths,
        view: f32,
    ) -> bool {
        // `Tab` et `Échap` sortent du champ.
        let filter = EventFilter {
            horizontal_arrows: true,
            vertical_arrows: true,
            tab: false,
            escape: false,
        };
        ui.memory_mut(|memory| memory.set_focus_lock_filter(options.id, filter));
        let now = ui.input(|input| input.time);
        self.history.start(self.selection, now);
        let mut events = ui.input(|input| input.filtered_events(&filter));
        // RG-149 : « Couper » choisi dans le menu.
        if std::mem::take(&mut self.cuts) {
            events.push(Event::Cut);
        }
        let revision = self.revision;
        for event in events {
            let before = (self.revision, self.selection);
            match event {
                Event::Copy => self.copy(ui, options),
                Event::Cut => {
                    self.copy(ui, options);
                    self.type_text("", now);
                }
                Event::Paste(text) => {
                    self.is_composing = false;
                    self.insert(&text, options, now);
                }
                Event::Text(text) if !matches!(text.as_str(), "" | "\n" | "\r") => {
                    self.type_text(&text, now);
                }
                Event::Ime(event) => self.compose(event, now),
                Event::AccessKitActionRequest(accesskit::ActionRequest {
                    action: accesskit::Action::ReplaceSelectedText,
                    target_node,
                    data: Some(accesskit::ActionData::Value(text)),
                    ..
                }) if target_node == options.id.accesskit_id() => {
                    self.insert(&text, options, now);
                }
                Event::Key {
                    key: Key::Enter,
                    pressed: true,
                    modifiers,
                    ..
                } if options.is_single_line && !modifiers.command => {
                    ui.memory_mut(|memory| memory.surrender_focus(options.id));
                    break;
                }
                Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } => self.press(ui, key, modifiers, view, now, widths),
                _ => {}
            }
            self.refresh_rows(widths);
            if before != (self.revision, self.selection) {
                self.acted_at = now;
            }
        }
        self.revision != revision
    }

    /// Une technologie d'assistance peut remplacer tout le texte, même sans le clavier.
    pub(super) fn replace_if_asked(&mut self, ui: &Ui, options: &Options<'_>) -> bool {
        let asked = ui.input(|input| {
            let requests = input.accesskit_action_requests(options.id, accesskit::Action::SetValue);
            let texts = requests.filter_map(|request| match &request.data {
                Some(accesskit::ActionData::Value(text)) => Some(text.to_string()),
                _ => None,
            });
            texts.last()
        });
        let Some(text) = asked else {
            return false;
        };
        self.select_all();
        self.insert(&text, options, ui.input(|input| input.time));
        true
    }

    /// RG-86 : un texte masqué ne se copie pas.
    fn copy(&self, ui: &Ui, options: &Options<'_>) {
        if !self.selection.is_empty() && !options.is_masked {
            ui.copy_text(self.text[self.selection.range()].to_owned());
        }
    }

    fn insert(&mut self, text: &str, options: &Options<'_>, now: f64) {
        if options.is_single_line {
            self.type_text(&text.replace(['\r', '\n'], " "), now);
        } else {
            self.type_text(text, now);
        }
    }

    /// À la place de la sélection.
    fn type_text(&mut self, text: &str, now: f64) {
        let before = self.selection;
        let edit = self.replace(before.range(), text);
        self.move_to(edit.start + edit.added, false);
        self.history.record(edit, [before, self.selection], now);
    }

    /// Une saisie composée, comme un emoji du panneau de Windows. Ce qui n'est pas encore validé reste
    /// sélectionné, et la suite le remplace.
    fn compose(&mut self, event: ImeEvent, now: f64) {
        let (text, is_done) = match event {
            ImeEvent::Preedit { text, .. } => (text, false),
            ImeEvent::Commit(text) => (text, true),
            _ => return,
        };
        if matches!(text.as_str(), "\n" | "\r") || (text.is_empty() && !self.is_composing) {
            return;
        }
        let start = self.selection.range().start;
        self.type_text(&text, now);
        self.is_composing = !is_done && !text.is_empty();
        if self.is_composing {
            self.selection.origin = start;
        }
    }

    fn press(
        &mut self,
        ui: &Ui,
        key: Key,
        modifiers: Modifiers,
        view: f32,
        now: f64,
        widths: &mut Widths,
    ) {
        // `Alt Gr` compte comme `Ctrl` + `Alt` : ce n'est pas un raccourci.
        let ctrl = modifiers.command && !modifiers.alt;
        let shift = modifiers.shift;
        let reach = if ctrl { Reach::Word } else { Reach::Letter };
        let cursor = self.selection.cursor;
        match key {
            Key::Enter if !ctrl => self.type_text("\n", now),
            Key::Backspace => self.erase_to(selection::before(&self.text, cursor, reach), now),
            // `Maj` + `Suppr` est « Couper » dans Windows.
            Key::Delete if !shift => {
                self.erase_to(selection::after(&self.text, cursor, reach), now);
            }
            // La vue ne bouge pas : la fin du texte peut être loin.
            Key::A if ctrl => self.select_all(),
            Key::Z if ctrl && !shift => self.undo_or_redo(Way::Undo),
            Key::Z | Key::Y if ctrl => self.undo_or_redo(Way::Redo),
            Key::ArrowLeft if !shift && !ctrl && !self.selection.is_empty() => {
                self.move_to(self.selection.range().start, false);
            }
            Key::ArrowRight if !shift && !ctrl && !self.selection.is_empty() => {
                self.move_to(self.selection.range().end, false);
            }
            Key::ArrowLeft => self.move_to(selection::before(&self.text, cursor, reach), shift),
            Key::ArrowRight => self.move_to(selection::after(&self.text, cursor, reach), shift),
            Key::ArrowUp => self.move_rows(ui, -1, shift, widths),
            Key::ArrowDown => self.move_rows(ui, 1, shift, widths),
            Key::PageUp | Key::PageDown => {
                let rows = (view / self.row_height(ui)) as isize - 1;
                let rows = rows.max(1);
                let rows = if key == Key::PageUp { -rows } else { rows };
                self.move_rows(ui, rows, shift, widths);
            }
            Key::Home if ctrl => self.move_to(0, shift),
            Key::End if ctrl => self.move_to(self.text.len(), shift),
            Key::Home | Key::End => {
                let Some(rows) = &self.rows else {
                    return;
                };
                let row = self.cursor_row(rows);
                let range = rows.range(&self.text, row);
                if key == Key::Home {
                    self.move_to(range.start, shift);
                } else {
                    let is_cut = rows.is_cut(&self.text, row);
                    self.move_to(range.end, shift);
                    self.is_at_row_end = is_cut;
                }
            }
            _ => {}
        }
    }

    pub(super) fn select_all(&mut self) {
        self.selection = Selection {
            origin: 0,
            cursor: self.text.len(),
        };
        self.is_at_row_end = false;
        self.wanted_x = None;
    }

    /// Place le curseur et l'amène à l'écran.
    pub(super) fn move_to(&mut self, place: usize, extends: bool) {
        self.selection.cursor = place;
        if !extends {
            self.selection.origin = place;
        }
        self.is_at_row_end = false;
        self.wanted_x = None;
        self.follows_cursor = true;
    }

    /// Efface la sélection, ou jusqu'à `place`.
    fn erase_to(&mut self, place: usize, now: f64) {
        let before = self.selection;
        if before.is_empty() {
            self.selection.origin = place;
        }
        let edit = self.replace(self.selection.range(), "");
        self.move_to(edit.start, false);
        self.history.record(edit, [before, self.selection], now);
    }

    fn undo_or_redo(&mut self, way: Way) {
        if let Some((selection, changed)) = self.history.go(way, &mut self.text) {
            self.follow(changed);
            self.move_to(selection.cursor, false);
            self.selection.origin = selection.origin;
        }
    }

    /// Vers le haut si c'est négatif. La colonne visée reste la même à travers une rangée plus courte.
    fn move_rows(&mut self, ui: &Ui, count: isize, extends: bool, widths: &mut Widths) {
        let Some(rows) = &self.rows else {
            return;
        };
        let caret = self.caret(ui, rows, widths);
        let x = self.wanted_x.unwrap_or(caret.left());
        let row = self.cursor_row(rows).checked_add_signed(count);
        let last = rows.count() - 1;
        let wanted = match row {
            Some(row) if row <= last => row,
            // Une page de plus que le texte s'arrête au bout, comme une rangée de plus.
            Some(_) => return self.move_to(self.text.len(), extends),
            None => return self.move_to(0, extends),
        };
        let height = self.row_height(ui);
        let at = vec2(x, (wanted as f32 + 0.5) * height);
        let (place, is_at_row_end) = self.place_at(ui, rows, at, widths);
        self.move_to(place, extends);
        self.is_at_row_end = is_at_row_end;
        self.wanted_x = Some(x);
    }
}
