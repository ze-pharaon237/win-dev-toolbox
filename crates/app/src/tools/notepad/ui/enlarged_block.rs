//! Un bloc de code affiché dans tout l'espace de l'outil, toujours modifiable (RG-345).

use std::ops::Range;

use eframe::egui::{Align, Key, Layout, Modifiers, Rect, Ui};

use super::{actions::Action, note_editor::NoteEditor, note_editor::NoteRequest};
use crate::tools::notepad::{
    domain::{
        copied_text::CopiedText, editing::Editing, line_kind::LineKind, outline, shortcuts::HeldKey,
    },
    texts::Texts,
};

pub struct EnlargedBlock {
    /// Ses lignes dans la note.
    block: Range<usize>,
    language: Option<String>,
    editing: Editing,
    editor: NoteEditor,
    seen_revision: u64,
}

impl EnlargedBlock {
    pub fn new(note: &Editing, line: usize) -> Self {
        let lines = note.text().lines();
        let block = outline::block(lines, line);
        let language = match lines[block.start].kind() {
            LineKind::Code(code) => code.language.as_deref().map(str::to_owned),
            _ => None,
        };
        Self {
            language,
            editing: Editing::of_block(lines[block.clone()].to_vec()),
            editor: NoteEditor::bare(),
            seen_revision: 0,
            block,
        }
    }

    pub fn show_header(&mut self, ui: &mut Ui, texts: &Texts, actions: &mut Vec<Action>) {
        if ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape)) {
            actions.push(Action::ShowNote);
        }
        ui.horizontal(|ui| {
            ui.label(self.language.as_deref().unwrap_or(&texts.plain_text));
            ui.weak(texts.lines(self.editing.text().lines().len()));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button(&texts.reduce).clicked() {
                    actions.push(Action::ShowNote);
                }
                if ui.button(&texts.copy_code).clicked() {
                    ui.copy_text(self.editing.code(0));
                    actions.push(Action::Note(NoteRequest::CodeCopied));
                    self.editor.take_focus();
                }
            });
        });
    }

    pub fn show(
        &mut self,
        ui: &mut Ui,
        area: Rect,
        note: &mut Editing,
        copied: &mut CopiedText,
        texts: &Texts,
    ) {
        let (editing, editor) = (&mut self.editing, &mut self.editor);
        editor.show(ui, area, editing, copied, texts, HeldKey::Off);
        // À chaque changement : la note est ainsi enregistrée comme d'habitude (RG-356).
        if self.seen_revision != editing.revision() {
            self.seen_revision = editing.revision();
            self.block = note.replace_block(&self.block, editing.text().lines());
        }
    }
}
