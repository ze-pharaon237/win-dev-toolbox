//! Un bloc de code affiché dans tout l'espace de l'outil, toujours modifiable (RG-345).

use std::ops::Range;

use eframe::egui::{Align, Key, Layout, Modifiers, Popup, Rect, Ui};

use crate::{
    core::code_colors::CodeLanguage,
    tools::notepad::{
        domain::{copied_text::CopiedText, editing::Editing, shortcuts::HeldKey, text::outline},
        texts::Texts,
        ui::{
            actions::{Action, ViewAction},
            formatting_bar::language_menu,
            note_editor::{EditorOptions, NoteEditor, NoteRequest},
        },
    },
};

pub struct EnlargedBlock {
    /// Ses lignes dans la note.
    block: Range<usize>,
    editing: Editing,
    editor: NoteEditor,
    seen_revision: u64,
}

impl EnlargedBlock {
    pub fn new(note: &Editing, line: usize) -> Self {
        let lines = note.text().lines();
        let block = outline::block(lines, line);
        Self {
            editing: Editing::of_block(lines[block.clone()].to_vec()),
            editor: NoteEditor::bare(),
            seen_revision: 0,
            block,
        }
    }

    pub fn show_header(&mut self, ui: &mut Ui, texts: &Texts, actions: &mut Vec<Action>) {
        // `Échap` ferme d'abord le menu des langages.
        let is_menu_open = Popup::is_any_open(ui.ctx());
        if !is_menu_open && ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape)) {
            actions.push(Action::View(ViewAction::ShowNote));
        }
        ui.horizontal(|ui| {
            let button = ui.button(language_menu::label(self.editing.text().lines(), 0, texts));
            let current = self.editing.language(0);
            if let Some(language) = language_menu::show(ui, &button, false, texts, current) {
                self.editing.set_language(0, language);
                self.editor.take_focus();
                actions.push(Action::Note(NoteRequest::LanguageChosen(language)));
            }
            button.on_hover_text(&texts.language_of_block);
            let current = self.editing.indent(0);
            let button = ui.button(language_menu::indent_label(current, texts));
            if let Some(indent) = language_menu::show_indents(ui, &button, texts, current) {
                self.editing.set_indent(0, indent);
                self.editor.take_focus();
                actions.push(Action::Note(NoteRequest::IndentChosen(indent)));
            }
            ui.weak(texts.lines(self.editing.text().lines().len()));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button(&texts.common().reduce).clicked() {
                    actions.push(Action::View(ViewAction::ShowNote));
                }
                if ui.button(&texts.fields().copy).clicked() {
                    ui.copy_text(self.editing.code(0));
                    actions.push(Action::Note(NoteRequest::CodeCopied));
                    self.editor.take_focus();
                }
                let is_json = self.editing.language(0) == Some(CodeLanguage::Json);
                if is_json && ui.button(&texts.format_json).clicked() {
                    if let Err(line) = self.editing.format_json(0) {
                        actions.push(Action::Note(NoteRequest::JsonIncorrect(line)));
                    }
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
        size_limit: Option<usize>,
    ) -> Option<NoteRequest> {
        let (editing, editor) = (&mut self.editing, &mut self.editor);
        // RG-430 : la limite vaut pour toute la note.
        let rest = note.text().size().saturating_sub(editing.text().size());
        let options = EditorOptions {
            move_key: HeldKey::Off,
            converts_markdown: false,
            size_limit: size_limit.map(|limit| limit.saturating_sub(rest)),
            found: &[],
            marked_line: None,
        };
        let request = editor.show(ui, area, editing, copied, texts, options);
        // À chaque changement : la note est ainsi enregistrée comme d'habitude (RG-356).
        if self.seen_revision != editing.revision() {
            self.seen_revision = editing.revision();
            self.block = note.replace_block(&self.block, editing.text().lines());
        }
        request
    }
}
