//! Un bloc de code affiché dans tout l'espace de l'outil, toujours modifiable (RG-345).

use std::ops::Range;

use eframe::egui::{
    Align, Button, CursorIcon, Key, Layout, Modifiers, Popup, Rect, RichText, Stroke, StrokeKind,
    Ui, UiBuilder, vec2,
};

use crate::{
    core::code_colors::CodeLanguage,
    tools::notepad::{
        domain::{
            copied_text::CopiedText, default_styles::TitleLooks, editing::Editing,
            shortcuts::HeldKey, text::outline,
        },
        texts::Texts,
        themes,
        ui::{
            actions::{Action, ViewAction},
            formatting_bar::language_menu,
            note_editor::{EditorOptions, NoteEditor, NoteRequest},
        },
    },
    ui::{style, theme},
};

/// Ce qui reste de la page autour du bloc.
const PAGE_ROOM: f32 = 12.0;
const BLOCK_RADIUS: u8 = 6;
const HEADER: f32 = 30.0;
const HEADER_PADDING: f32 = 12.0;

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

    pub fn editing(&self) -> &Editing {
        &self.editing
    }

    /// Le même en-tête que dans la note, « Réduire » à la place d'« Agrandir ».
    fn show_header(&mut self, ui: &mut Ui, texts: &Texts, actions: &mut Vec<Action>) {
        // `Échap` ferme d'abord le menu des langages.
        let is_menu_open = Popup::is_any_open(ui.ctx());
        if !is_menu_open && ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape)) {
            actions.push(Action::View(ViewAction::ShowNote));
        }
        let weak = ui.visuals().weak_text_color();
        // fix-0018 : les boutons réagissent à la souris comme dans la note (RG-392). Leur couleur vient donc du
        // style, qui en change sous la souris, et non du texte.
        let visuals = ui.visuals_mut();
        visuals.widgets.inactive.fg_stroke.color = weak;
        visuals.interact_cursor = Some(CursorIcon::PointingHand);
        let label = |text: &str| Button::new(RichText::new(text).small()).frame(false);
        let button = ui.add(label(&language_menu::label(
            self.editing.text().lines(),
            0,
            texts,
        )));
        let current = self.editing.language(0);
        if let Some(language) = language_menu::show(ui, &button, false, texts, current) {
            self.editing.set_language(0, language);
            self.editor.take_focus();
            actions.push(Action::Note(NoteRequest::LanguageChosen(language)));
        }
        button.on_hover_text(&texts.language_of_block);
        let count = texts.lines(self.editing.text().lines().len());
        ui.label(RichText::new(count).small().color(weak));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui.add(label(&texts.common().reduce)).clicked() {
                actions.push(Action::View(ViewAction::ShowNote));
            }
            if ui.add(label(&texts.fields().copy)).clicked() {
                ui.copy_text(self.editing.code(0));
                actions.push(Action::Note(NoteRequest::CodeCopied));
                self.editor.take_focus();
            }
            let is_json = self.editing.language(0) == Some(CodeLanguage::Json);
            if is_json && ui.add(label(&texts.format_json)).clicked() {
                if let Err(line) = self.editing.format_json(0) {
                    actions.push(Action::Note(NoteRequest::JsonIncorrect(line)));
                }
                self.editor.take_focus();
            }
            let current = self.editing.indent(0);
            let button = ui.add(label(&language_menu::indent_label(current, texts)));
            if let Some(indent) = language_menu::show_indents(ui, &button, texts, current) {
                self.editing.set_indent(0, indent);
                self.editor.take_focus();
                actions.push(Action::Note(NoteRequest::IndentChosen(indent)));
            }
        });
    }

    #[expect(clippy::too_many_arguments, reason = "la note, et ce qui l'entoure")]
    pub fn show(
        &mut self,
        ui: &mut Ui,
        area: Rect,
        note: &mut Editing,
        copied: &mut CopiedText,
        texts: &Texts,
        size_limit: Option<usize>,
        zoom: u16,
        actions: &mut Vec<Action>,
    ) -> Option<NoteRequest> {
        // RG-591 : la page reste autour du bloc, qui garde son fond, sa bordure et son en-tête.
        let visuals = ui.visuals();
        let page_edge = visuals.widgets.noninteractive.bg_stroke;
        let page_fill = visuals.window_fill;
        let line = visuals.window_stroke;
        let code = [themes::CODE_FILL, themes::CODE_EDGE];
        let [code_fill, code_edge] = code.map(|role| theme::tool_color(visuals, role));
        let block = area.shrink(PAGE_ROOM);
        let painter = ui.painter();
        let inside = StrokeKind::Inside;
        painter.rect(area, style::CARD_RADIUS, page_fill, page_edge, inside);
        let edge = Stroke::new(1.0, code_edge);
        painter.rect(block, BLOCK_RADIUS, code_fill, edge, inside);
        let bottom = block.top() + HEADER;
        painter.hline(block.x_range(), bottom, line);
        let header = block.with_max_y(bottom).shrink2(vec2(HEADER_PADDING, 0.0));
        let mut header_ui = ui.new_child(
            UiBuilder::new()
                .max_rect(header)
                .id_salt("block_header")
                .layout(Layout::left_to_right(Align::Center)),
        );
        header_ui.spacing_mut().item_spacing.x = 2.0 * HEADER_PADDING;
        self.show_header(&mut header_ui, texts, actions);
        let area = block.with_min_y(bottom + 1.0);
        let (editing, editor) = (&mut self.editing, &mut self.editor);
        // RG-430 : la limite vaut pour toute la note.
        let rest = note.text().size().saturating_sub(editing.text().size());
        let options = EditorOptions {
            move_key: HeldKey::Off,
            converts_markdown: false,
            size_limit: size_limit.map(|limit| limit.saturating_sub(rest)),
            found: &[],
            marked_line: None,
            zoom,
            titles: TitleLooks::default(),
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
