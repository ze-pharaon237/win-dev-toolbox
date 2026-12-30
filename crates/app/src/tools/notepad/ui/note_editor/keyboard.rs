//! Le clavier dans la note. Les raccourcis de mise en forme viennent avec la livraison 2 (F-79).

use eframe::egui::{Event, EventFilter, ImeEvent, Key, Modifiers, Ui, ViewportCommand, vec2};

use super::NoteEditor;
use crate::tools::notepad::domain::{
    copied_text::CopiedText,
    editing::{Editing, Reach},
    note_text::Place,
};

/// Le presse-papiers répond à l'image suivante. Passé ce délai, il était vide.
const PASTE_FRAMES: u64 = 3;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Direction {
    Up,
    Down,
}

impl NoteEditor {
    pub(super) fn handle_keyboard(
        &mut self,
        ui: &Ui,
        filter: &EventFilter,
        view: f32,
        editing: &mut Editing,
        copied: &mut CopiedText,
    ) {
        for event in ui.input(|input| input.filtered_events(filter)) {
            let is_handled = match event {
                Event::Text(text) | Event::Ime(ImeEvent::Commit(text)) if !text.is_empty() => {
                    editing.type_text(&text);
                    true
                }
                Event::Paste(text) => {
                    self.paste(ui, editing, copied, &text);
                    true
                }
                Event::Copy => {
                    copy(ui, editing, copied);
                    false
                }
                Event::Cut => {
                    cut(ui, editing, copied);
                    true
                }
                Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } => self.press(ui, key, modifiers, view, editing),
                _ => false,
            };
            if is_handled {
                self.follow_text(editing);
                self.acted(ui);
            }
        }
    }

    /// Rend faux si la touche ne fait rien ici.
    fn press(
        &mut self,
        ui: &Ui,
        key: Key,
        modifiers: Modifiers,
        view: f32,
        editing: &mut Editing,
    ) -> bool {
        // `Alt Gr` compte comme `Ctrl` + `Alt` : ce n'est pas un raccourci (RG-372).
        let ctrl = modifiers.command && !modifiers.alt;
        let shift = modifiers.shift;
        let step = |letter: Reach, word: Reach| if ctrl { word } else { letter };
        let previous = step(Reach::PreviousLetter, Reach::PreviousWord);
        let next = step(Reach::NextLetter, Reach::NextWord);
        match key {
            Key::Enter if !ctrl => editing.start_line(),
            Key::Backspace => editing.erase(previous),
            Key::Delete => editing.erase(next),
            Key::A if ctrl => {
                editing.select_all();
                // La vue ne bouge pas : la fin de la note peut être loin.
                return false;
            }
            Key::Z if ctrl && !shift => editing.undo(),
            Key::Z | Key::Y if ctrl => editing.redo(),
            // RG-393 : egui ne traite que `Ctrl` + `V`.
            Key::V if ctrl && shift => {
                self.ask_paste(ui, true);
                return false;
            }
            Key::ArrowLeft => self.step(editing, previous, shift),
            Key::ArrowRight => self.step(editing, next, shift),
            Key::ArrowUp => self.move_row(ui, Direction::Up, shift, editing),
            Key::ArrowDown => self.move_row(ui, Direction::Down, shift, editing),
            Key::PageUp => self.move_page(ui, Direction::Up, shift, view, editing),
            Key::PageDown => self.move_page(ui, Direction::Down, shift, view, editing),
            Key::Home if ctrl => self.move_to(editing, Place::default(), shift),
            Key::End if ctrl => {
                let end = editing.text().end();
                self.move_to(editing, end, shift);
            }
            Key::Home | Key::End => self.move_in_row(ui, key == Key::End, shift, editing),
            _ => return false,
        }
        true
    }

    fn step(&mut self, editing: &mut Editing, reach: Reach, extends: bool) {
        self.row_end = None;
        self.wanted_x = None;
        editing.step(reach, extends);
    }

    fn move_to(&mut self, editing: &mut Editing, place: Place, extends: bool) {
        self.row_end = None;
        self.wanted_x = None;
        editing.move_to(place, extends);
    }

    /// Une ligne de l'écran, et non de la note.
    fn move_row(&mut self, ui: &Ui, direction: Direction, extends: bool, editing: &mut Editing) {
        let (mut piece, caret) = self.caret(ui, editing.selection().cursor);
        let x = self.wanted_x.unwrap_or(caret.left());
        let mut galley = self.layout.galley(ui, piece);
        let mut y = match direction {
            Direction::Up => caret.top() - 1.0,
            Direction::Down => caret.bottom() + 1.0,
        };
        let is_outside = match direction {
            Direction::Up => y < 0.0,
            Direction::Down => y > galley.size().y,
        };
        if is_outside {
            let neighbor = match direction {
                Direction::Up => self.layout.previous(piece),
                Direction::Down => self.layout.next(piece),
            };
            let Some(neighbor) = neighbor else {
                // Déjà sur la première ou la dernière : jusqu'au bout.
                let place = match direction {
                    Direction::Up => Place::default(),
                    Direction::Down => editing.text().end(),
                };
                return self.move_to(editing, place, extends);
            };
            piece = neighbor;
            galley = self.layout.galley(ui, piece);
            y = match direction {
                Direction::Up => galley.size().y - 1.0,
                Direction::Down => 1.0,
            };
        }
        let place = self.place_in(piece, &galley, x, y);
        editing.move_to(place, extends);
        self.wanted_x = Some(x);
    }

    fn move_page(
        &mut self,
        ui: &Ui,
        direction: Direction,
        extends: bool,
        view: f32,
        editing: &mut Editing,
    ) {
        let (_, caret) = self.caret(ui, editing.selection().cursor);
        let rows = (view / caret.height().max(1.0)).max(2.0) as usize - 1;
        for _ in 0..rows {
            self.move_row(ui, direction, extends, editing);
        }
    }

    /// `Origine` et `Fin` : dans la ligne de l'écran.
    fn move_in_row(&mut self, ui: &Ui, to_end: bool, extends: bool, editing: &mut Editing) {
        let (piece, caret) = self.caret(ui, editing.selection().cursor);
        let galley = self.layout.galley(ui, piece);
        let cursor = galley.cursor_from_pos(vec2(caret.left(), caret.center().y));
        let cursor = if to_end {
            galley.cursor_end_of_row(&cursor)
        } else {
            galley.cursor_begin_of_row(&cursor)
        };
        let place = self.place_of(piece, cursor);
        editing.move_to(place, extends);
        self.wanted_x = None;
    }

    /// RG-14 : la fenêtre lit le presse-papiers maintenant, et le texte arrive comme avec `Ctrl` + `V`.
    pub(super) fn ask_paste(&mut self, ui: &Ui, is_plain: bool) {
        self.plain_paste = is_plain.then(|| ui.ctx().cumulative_frame_nr());
        ui.ctx().send_viewport_cmd(ViewportCommand::RequestPaste);
    }

    fn paste(&mut self, ui: &Ui, editing: &mut Editing, copied: &CopiedText, text: &str) {
        let now = ui.ctx().cumulative_frame_nr();
        let asked = self.plain_paste.take();
        let is_plain = asked.is_some_and(|asked| now <= asked + PASTE_FRAMES);
        editing.paste(copied.paste(text, is_plain));
    }
}

/// RG-327
pub(super) fn copy(ui: &Ui, editing: &Editing, copied: &mut CopiedText) {
    if !editing.selection().is_empty() {
        ui.copy_text(copied.keep(editing.selected_lines()));
    }
}

pub(super) fn cut(ui: &Ui, editing: &mut Editing, copied: &mut CopiedText) {
    if !editing.selection().is_empty() {
        ui.copy_text(copied.keep(editing.cut()));
    }
}
