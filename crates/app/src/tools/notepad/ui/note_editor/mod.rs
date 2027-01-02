//! L'éditeur de la note : un seul texte continu, mis en forme (F-64, RG-323). egui n'en a pas : ses
//! champs mettent tout le texte en page à chaque frappe.
//! La note et ses règles sont dans `domain/editing.rs`. Ici, seulement l'écran, le clavier et la souris.

use std::sync::Arc;

use eframe::egui::{
    EventFilter, Galley, IMEPurpose, Id, Painter, Rect, Response, Sense, Stroke, StrokeKind,
    TextStyle, Ui, UiBuilder, WidgetInfo,
    accesskit::Role,
    output::IMEOutput,
    pos2,
    text::{CCursor, CCursorRange, CharIndex},
    text_selection::visuals::{paint_text_cursor, paint_text_selection},
    vec2,
};

use crate::{
    core::{
        code_colors::{CodeLanguage, CodeToken},
        zoom::{self, ZoomMove},
    },
    tools::notepad::{
        PasteRefusal,
        domain::{
            copied_text::CopiedText,
            default_styles::TitleLooks,
            editing::{Direction, Editing, Selection},
            search::Found,
            shortcuts::HeldKey,
            text::{code_indent::CodeIndent, note_text::Place, outline},
        },
        texts::Texts,
        themes,
        ui::formatted_text,
    },
    ui::{components::text_field::line_numbers, style, theme},
};
use {
    block_scroll::{BlockPlace, BlockScroll, Wheel},
    line_buttons::{HeldMove, LineAction, LineButtons},
    line_layout::{LineLayout, Piece},
    link_click::ClickedLink,
    scroll::{Scroll, Shown},
    zooming::Zooming,
};

mod block_scroll;
mod card_frames;
mod context_menu;
mod found_marks;
mod keyboard;
mod line_buttons;
mod line_colors;
mod line_layout;
pub mod line_room;
mod link_click;
mod mouse;
mod scroll;
pub mod scroll_bar;
mod zooming;

/// Entre le bord et le texte.
const PADDING: f32 = 12.0;
/// Le bout de sélection qui montre qu'un retour à la ligne est pris.
const LINE_BREAK_WIDTH: f32 = 6.0;

#[derive(Default)]
pub struct NoteEditor {
    layout: LineLayout,
    scroll: Scroll,
    /// La colonne visée par `↑` et `↓`, même à travers une ligne plus courte.
    wanted_x: Option<f32>,
    /// Le curseur est à la fin d'une ligne de l'écran, et non au début de la suivante : c'est le même
    /// endroit du texte.
    row_end: Option<Place>,
    /// Le curseur doit être ramené à l'écran.
    follows_cursor: bool,
    /// RG-757 : une ligne à montrer aussi, au-dessus de lui.
    shown_first: Option<usize>,
    /// RG-740 : la hauteur cachée par la barre de recherche, en haut de la note.
    covered: f32,
    /// Après un clic dans la barre ou dans un menu, le clavier revient à la note.
    takes_focus: bool,
    /// RG-393 : le texte demandé au presse-papiers arrive juste après cette image.
    plain_paste: Option<u64>,
    /// L'heure de la dernière action, pour le clignotement du curseur.
    acted_at: f64,
    /// Le deuxième clic d'un double-clic ne doit pas déplacer le curseur en tremblant.
    is_selecting: bool,
    /// RG-383 : un clic sous la note, à traiter à la fin de l'image.
    writes_below: bool,
    /// RG-396
    held_move: Option<HeldMove>,
    moved: Option<Moved>,
    /// Ce que la page doit faire, trouvé au clavier ou sur un lien.
    request: Option<NoteRequest>,
    /// RG-389 : le menu des langages est ouvert, et reçoit le clavier.
    is_menu_open: bool,
    /// RG-432 : celui du dernier clic droit.
    menu_link: Option<ClickedLink>,
    /// RG-345, RG-583 : un bloc de code agrandi, posé sur le fond du bloc, avec ses propres numéros.
    is_block: bool,
    /// RG-670
    wheel: Option<Wheel>,
    block_places: Vec<BlockPlace>,
    /// À faire au début de la prochaine image : ce qui est déjà choisi pour celle-ci ne change plus.
    next_block_scroll: Option<BlockScroll>,
    /// RG-685, RG-689
    zooming: Zooming,
}

/// RG-396 : l'élément que je viens de déplacer, encadré jusqu'à ce que je fasse autre chose.
struct Moved {
    line: usize,
    revision: u64,
    selection: Selection,
}

/// Ce que la page doit faire après un clic dans la note.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoteRequest {
    /// RG-345 : le bloc de code qui commence à cette ligne.
    Enlarge(usize),
    /// RG-386 : un accordéon vient de disparaître.
    Removed,
    /// RG-346
    CodeCopied,
    /// RG-349
    LinkCopied,
    /// RG-369, RG-783
    PasteRefused(PasteRefusal),
    /// RG-425 : le bouton reprendra ce langage.
    LanguageChosen(CodeLanguage),
    /// RG-441
    IndentChosen(CodeIndent),
    /// RG-442 : à cette ligne du bloc.
    JsonIncorrect(usize),
    /// RG-685
    Zoom(ZoomMove),
}

/// Ce que les réglages et la recherche changent dans la note.
#[derive(Clone, Copy)]
pub struct EditorOptions<'a> {
    /// RG-398
    pub move_key: HeldKey,
    /// RG-395
    pub converts_markdown: bool,
    /// RG-369 : en octets.
    pub size_limit: Option<usize>,
    /// RG-426 : dans l'ordre de la note.
    pub found: &'a [Found],
    /// RG-465 : la ligne dont le numéro est marqué.
    pub marked_line: Option<usize>,
    /// RG-685 : en pour cent.
    pub zoom: u16,
    /// RG-690
    pub titles: TitleLooks,
}

/// Ce qui ne change pas pendant une image.
struct Frame<'a> {
    id: Id,
    /// La place du texte.
    text: Rect,
    texts: &'a Texts,
    /// RG-686 : 1 à 100 %.
    zoom: f32,
    /// Celui des largeurs autour du texte.
    across: f32,
}

impl NoteEditor {
    /// RG-355 : au même endroit que la dernière fois.
    pub fn at_line(line: usize) -> Self {
        Self {
            scroll: Scroll::at_line(line),
            takes_focus: true,
            ..Self::default()
        }
    }

    /// RG-345 : pour un bloc de code agrandi.
    pub fn bare() -> Self {
        Self {
            layout: LineLayout::bare(),
            is_block: true,
            takes_focus: true,
            ..Self::default()
        }
    }

    /// RG-463 : pour le code source d'une note.
    pub fn numbered(line: usize) -> Self {
        Self {
            scroll: Scroll::at_line(line),
            is_block: false,
            ..Self::bare()
        }
    }

    pub fn top_line(&self) -> usize {
        self.scroll.line()
    }

    pub fn take_focus(&mut self) {
        self.takes_focus = true;
    }

    /// Le curseur vient d'être placé par un bouton : il faut l'amener à l'écran.
    pub fn show_cursor(&mut self) {
        self.follows_cursor = true;
        self.takes_focus = true;
    }

    /// RG-757 : avant le curseur, le titre du jour qui vient d'être créé.
    pub fn show_first(&mut self, line: Option<usize>) {
        self.shown_first = line;
    }

    /// Amène le curseur à l'écran, sans prendre le clavier à la barre de recherche.
    pub fn reveal_cursor(&mut self) {
        self.follows_cursor = true;
    }

    /// RG-740 : ce qui est posé sur le haut de la note. Le curseur n'est jamais amené dessous.
    pub fn set_covered(&mut self, height: f32) {
        self.covered = height;
    }

    /// Un champ de la page va prendre le clavier.
    pub fn leave_focus(&mut self) {
        self.takes_focus = false;
    }

    pub fn show(
        &mut self,
        ui: &mut Ui,
        area: Rect,
        editing: &mut Editing,
        copied: &mut CopiedText,
        texts: &Texts,
        options: EditorOptions<'_>,
    ) -> Option<NoteRequest> {
        let id = Id::unique("note_editor");
        let zoom = zoom::factor(options.zoom);
        // RG-686 : les petits textes et les numéros suivent, mais pas les menus.
        let ui = &mut ui.new_child(UiBuilder::new().max_rect(area));
        for font in ui.style_mut().text_styles.values_mut() {
            font.size *= zoom;
        }
        let inside = area.shrink(1.0);
        // RG-463, RG-581, RG-583
        let numbers = line_numbers::width(ui, editing.text().lines().len());
        let text = Rect::from_min_max(
            inside.min + vec2(PADDING + numbers, PADDING / 2.0),
            inside.max - vec2(PADDING.max(scroll_bar::WIDTH), 0.0),
        );
        let field = Rect::from_min_max(
            inside.min,
            pos2(inside.right() - scroll_bar::WIDTH, inside.bottom()),
        );
        let frame = Frame {
            id,
            text,
            texts,
            zoom,
            across: line_room::across(zoom),
        };
        let view = text.height();
        if !self.is_block {
            let fill = ui.visuals().window_fill;
            ui.painter().rect_filled(area, style::CARD_RADIUS, fill);
        }
        let response = ui.interact(field, id, Sense::click_and_drag());

        // Pas pendant le clic lui-même : egui retire le clavier à la note quand on clique ailleurs.
        if self.takes_focus && !ui.input(|input| input.pointer.any_click()) {
            self.takes_focus = false;
            ui.memory_mut(|memory| memory.request_focus(id));
        }
        let held = self.held_place(zoom, editing.selection().cursor);
        self.layout.set_looks(zoom, options.titles);
        self.layout
            .set_width(text.width().max(1.0), ui.pixels_per_point());
        let code = formatted_text::code_format(ui.visuals(), CodeToken::Plain);
        let mut code = code.font_id;
        code.size *= zoom;
        let code_row = ui.fonts_mut(|fonts| fonts.row_height(&code));
        self.layout.set_code_row(code_row);
        self.follow_text(editing);
        if let Some((piece, top)) = held.filter(|(piece, _)| self.layout.contains(*piece)) {
            self.scroll.hold(piece, top);
        }

        self.scroll_waiting_block(ui);
        if response.contains_pointer() {
            let points = ui.input(|input| input.smooth_scroll_delta()).y;
            self.turn_wheel(ui, -points);
        }
        let zoom_move = self.asked_zoom(ui, &response, text.top());
        scroll_bar::show(ui, id, inside, &mut self.scroll, &mut self.layout);

        let has_focus = ui.memory(|memory| memory.has_focus(id));
        if has_focus {
            // Les flèches et `Tab` restent dans la note. `Échap` en sort.
            let filter = EventFilter {
                tab: true,
                horizontal_arrows: true,
                vertical_arrows: true,
                escape: false,
            };
            ui.memory_mut(|memory| memory.set_focus_lock_filter(id, filter));
            if !self.is_menu_open {
                let revision = editing.revision();
                self.handle_keyboard(ui, &filter, view, editing, copied, options);
                if editing.revision() != revision {
                    self.reduce_left_blocks(editing);
                }
            }
        }
        // Avant de choisir les lignes à afficher : « Couper » peut en faire disparaître.
        response.context_menu(|ui| self.show_menu(ui, editing, copied, texts));
        if std::mem::take(&mut self.follows_cursor) {
            let cursor = editing.selection().cursor;
            self.reveal_in_block(ui, cursor);
            let first = self.shown_first.take().map(|line| Place::new(line, 0));
            for place in first.into_iter().chain([cursor]) {
                let (piece, caret) = self.caret(ui, place);
                let covered = self.covered;
                self.scroll
                    .reveal(ui, &mut self.layout, piece, caret, covered, view);
            }
        }
        if self.layout.read_colors(editing.text()) {
            ui.ctx().request_repaint();
        }
        let shown = self.scroll.settle(ui, &mut self.layout, view + PADDING);
        self.zooming.remember(&shown);
        self.follow_held_move(ui);
        let bars = self.show_block_bars(ui, field, &frame, &shown);
        let buttons = LineButtons::new(ui, field, &frame, &shown, self, editing, bars);
        self.is_menu_open = buttons.is_menu_open();
        self.handle_mouse(ui, &response, &frame, &shown, &buttons, editing);
        self.handle_links(ui, &response, &frame, &shown, &buttons, editing);
        let action = self.clicked_action(ui, &response, &buttons);

        let has_focus = ui.memory(|memory| memory.has_focus(id));
        self.paint(
            ui, area, &frame, &shown, &buttons, editing, options, has_focus,
        );
        response.widget_info(|| {
            let mut info = WidgetInfo::labeled(Role::MultilineTextInput, true, &texts.note);
            // Ce qui est affiché, et non toute la note : elle peut faire plusieurs Mo.
            let pieces = shown.iter().map(|shown| self.layout.text(shown.piece));
            info.current_text_value = Some(pieces.collect::<Vec<_>>().join("\n"));
            info
        });
        // En dernier : ce qui vient d'être dessiné suivait encore l'ancien texte.
        if std::mem::take(&mut self.writes_below) {
            editing.write_below();
            self.acted(ui);
            ui.ctx().request_repaint();
        }
        let request = action.and_then(|action| self.apply(ui, action, editing));
        request
            .or(self.request.take())
            .or(zoom_move.map(NoteRequest::Zoom))
    }

    /// RG-396 : dès que la souris bouge, un clic revient à ce qui est dessous.
    fn follow_held_move(&mut self, ui: &Ui) {
        let pointer = ui.input(|input| input.pointer.latest_pos());
        self.held_move.take_if(|held| pointer != Some(held.pointer));
    }

    fn clicked_action(
        &self,
        ui: &Ui,
        response: &Response,
        buttons: &LineButtons,
    ) -> Option<LineAction> {
        let Some(held) = self.held_move else {
            return buttons.clicked();
        };
        let is_clicked =
            response.contains_pointer() && ui.input(|input| input.pointer.primary_clicked());
        is_clicked.then_some(LineAction::Move(held.line, held.direction))
    }

    fn apply(&mut self, ui: &Ui, action: LineAction, editing: &mut Editing) -> Option<NoteRequest> {
        ui.ctx().request_repaint();
        self.takes_focus = true;
        match action {
            LineAction::Fold(line) => editing.toggle_fold(line),
            LineAction::ToggleDone(line) => editing.toggle_done(line),
            LineAction::Expand(line) => editing.toggle_expanded(line),
            LineAction::Move(line, direction) => {
                // RG-396 : au premier ou au dernier rang, ce clic ne fait rien.
                if !editing.can_move(line, direction) {
                    return None;
                }
                if editing.selection().cursor.line != line {
                    let at = editing.text().line(line).text().len();
                    editing.move_to(Place::new(line, at), false);
                }
                let line = self.move_element(ui, line, direction, editing)?;
                let pointer = ui.input(|input| input.pointer.latest_pos())?;
                self.held_move = Some(HeldMove {
                    line,
                    direction,
                    pointer,
                });
            }
            LineAction::Remove(line) => {
                editing.remove_element(line);
                self.acted(ui);
                return Some(NoteRequest::Removed);
            }
            LineAction::CopyCode(line) => {
                ui.copy_text(editing.code(line));
                return Some(NoteRequest::CodeCopied);
            }
            LineAction::Enlarge(line) => return Some(NoteRequest::Enlarge(line)),
            LineAction::SetHeight(line, height) => editing.set_block_height(line, height),
            LineAction::SetReducing(line, reduces) => editing.set_reducing(line, reduces),
            // Le menu s'ouvre tout seul.
            LineAction::PickLanguage(_) | LineAction::PickIndent(_) | LineAction::PickHeight(_) => {
            }
            LineAction::SetIndent(line, indent) => {
                editing.set_indent(line, indent);
                return Some(NoteRequest::IndentChosen(indent));
            }
            LineAction::FormatJson(line) => {
                if let Err(line) = editing.format_json(line) {
                    return Some(NoteRequest::JsonIncorrect(line));
                }
            }
            LineAction::SetLanguage(line, language) => {
                editing.set_language(line, language);
                return Some(NoteRequest::LanguageChosen(language));
            }
        }
        None
    }

    /// RG-676
    fn reduce_left_blocks(&mut self, editing: &mut Editing) {
        self.follow_text(editing);
        if !self.layout.has_whole_block() {
            return;
        }
        let cursor = editing.selection().cursor;
        let before = self.cursor_place(cursor);
        if editing.reduce_left_blocks() {
            self.follow_text(editing);
            self.keep_cursor_place(cursor, before);
        }
    }

    /// RG-385, RG-396
    fn move_element(
        &mut self,
        ui: &Ui,
        line: usize,
        direction: Direction,
        editing: &mut Editing,
    ) -> Option<usize> {
        let line = editing.move_element(line, direction)?;
        self.moved = Some(Moved {
            line,
            revision: editing.revision(),
            selection: editing.selection(),
        });
        self.acted(ui);
        Some(line)
    }

    fn moved_line(&self, editing: &Editing) -> Option<usize> {
        let moved = self.moved.as_ref()?;
        let is_current =
            moved.revision == editing.revision() && moved.selection == editing.selection();
        is_current.then(|| outline::element(editing.text().lines(), moved.line).start)
    }

    /// À appeler après chaque modification de la note.
    fn follow_text(&mut self, editing: &mut Editing) {
        let splices = editing.take_splices();
        self.layout.follow(editing.text(), &splices);
        self.scroll.stay_inside(&self.layout);
        if !splices.is_empty() {
            self.row_end = None;
            self.wanted_x = None;
        }
    }

    /// Une action vient de déplacer le curseur, ou de changer le texte.
    fn acted(&mut self, ui: &Ui) {
        self.follows_cursor = true;
        self.acted_at = ui.input(|input| input.time);
    }

    /// Le curseur, depuis le coin en haut à gauche de son morceau.
    fn caret(&mut self, ui: &Ui, place: Place) -> (Piece, Rect) {
        let (piece, at) = self.layout.piece_at(place);
        let galley = self.layout.galley(ui, piece);
        let letters = self.layout.text(piece)[..at].chars().count();
        let cursor = self.cursor(place, letters);
        let caret = galley.pos_from_cursor(cursor);
        (piece, caret.translate(self.layout.text_place(piece)))
    }

    fn cursor(&self, place: Place, letters: usize) -> CCursor {
        CCursor {
            index: CharIndex(letters),
            prefer_next_row: self.row_end != Some(place),
        }
    }

    /// L'endroit du texte à cette place du morceau.
    fn place_in(&mut self, piece: Piece, galley: &Galley, x: f32, y: f32) -> Place {
        let cursor = galley.cursor_from_pos(vec2(x, y) - self.layout.text_place(piece));
        self.place_of(piece, cursor)
    }

    fn place_of(&mut self, piece: Piece, cursor: CCursor) -> Place {
        let text = self.layout.text(piece);
        let at = text.char_indices().nth(cursor.index.0);
        let at = at.map_or(text.len(), |(at, _)| at);
        let place = self.layout.place(piece, at);
        self.row_end = (!cursor.prefer_next_row).then_some(place);
        place
    }

    #[expect(clippy::too_many_arguments, reason = "tout ce qui est affiché")]
    fn paint(
        &self,
        ui: &Ui,
        area: Rect,
        frame: &Frame<'_>,
        shown: &[Shown],
        buttons: &LineButtons,
        editing: &Editing,
        options: EditorOptions<'_>,
        has_focus: bool,
    ) {
        let visuals = ui.visuals();
        // RG-584 : une seule zone de texte, sa bordure ne dit pas où est le clavier.
        let edge = Stroke::new(1.0, visuals.widgets.noninteractive.bg_stroke.color);
        if !self.is_block {
            ui.painter()
                .rect_stroke(area, style::CARD_RADIUS, edge, StrokeKind::Inside);
        }
        let painter = ui.painter().with_clip_rect(Rect::from_min_max(
            pos2(area.left() + 1.0, area.top() + 1.0),
            pos2(area.right() - scroll_bar::WIDTH, area.bottom() - 1.0),
        ));
        if !editing.is_code_only() {
            let (layout, text) = (&self.layout, editing.text());
            let moved = self.moved_line(editing);
            card_frames::paint(&painter, visuals, frame, layout, text, shown, moved);
            line_buttons::paint_marks(ui, &painter, frame, shown, self, editing);
            paint_code_numbers(ui, painter.clip_rect(), frame, shown, self, editing);
        }
        if self.is_block {
            paint_code_numbers(ui, painter.clip_rect(), frame, shown, self, editing);
        } else {
            paint_numbers(ui, painter.clip_rect(), frame, shown, options.marked_line);
        }
        self.paint_found(&painter, visuals, frame, shown, options.found);
        let selection = editing.selection();
        for piece in shown {
            let clip = piece.clip(painter.clip_rect(), frame.text.top());
            let painter = painter.with_clip_rect(clip);
            let origin = frame.text.min + piece.text;
            let mut galley = Arc::clone(&piece.galley);
            if let Some((start, end, takes_break)) = self.selected_part(piece.piece, selection) {
                let range = CCursorRange::two(CCursor::new(start), CCursor::new(end));
                paint_text_selection(&mut galley, visuals, &range, None);
                if takes_break {
                    let place = galley.pos_from_cursor(galley.end());
                    let place = place.translate(origin.to_vec2());
                    let place =
                        Rect::from_min_size(place.min, vec2(LINE_BREAK_WIDTH, place.height()));
                    painter.rect_filled(place, 0.0, visuals.selection.bg_fill);
                }
            }
            painter.galley(origin, galley, visuals.text_color());
        }
        if editing.text().is_empty() {
            let font = TextStyle::Body.resolve(ui.style());
            let hint = frame.texts.empty_note.clone();
            let color = visuals.weak_text_color();
            let hint = painter.layout(hint, font, color, frame.text.width());
            painter.galley(frame.text.min, hint, color);
        }
        buttons.paint(ui, &painter);
        if has_focus && ui.input(|input| input.focused) {
            self.paint_cursor(ui, &painter, frame, shown, selection.cursor);
        }
    }

    fn paint_cursor(
        &self,
        ui: &Ui,
        painter: &Painter,
        frame: &Frame<'_>,
        shown: &[Shown],
        place: Place,
    ) {
        let (piece, at) = self.layout.piece_at(place);
        let Some(shown) = shown.iter().find(|shown| shown.piece == piece) else {
            return;
        };
        let letters = self.layout.text(piece)[..at].chars().count();
        let caret = shown
            .galley
            .pos_from_cursor(self.cursor(place, letters))
            .translate(frame.text.min.to_vec2() + shown.text);
        let painter = &painter.with_clip_rect(shown.clip(painter.clip_rect(), frame.text.top()));
        let elapsed = ui.input(|input| input.time) - self.acted_at;
        paint_text_cursor(ui, painter, caret, elapsed);
        // Sans cela, Windows n'envoie ni les emojis de son panneau, ni les autres saisies composées.
        ui.output_mut(|output| {
            output.ime = Some(IMEOutput {
                purpose: IMEPurpose::Normal,
                rect: frame.text,
                cursor_rect: caret,
                should_interrupt_composition: false,
            });
        });
    }

    /// La part sélectionnée d'un morceau, en caractères, et si le retour à la ligne en fait partie.
    fn selected_part(&self, piece: Piece, selection: Selection) -> Option<(usize, usize, bool)> {
        let (start, end) = (selection.start(), selection.end());
        let text = self.layout.text(piece);
        let first = self.layout.place(piece, 0);
        let last = self.layout.place(piece, text.len());
        let takes_break =
            self.layout.is_last_of_line(piece) && start <= last && end.line > piece.line;
        if selection.is_empty() || end < first || last < start {
            return None;
        }
        let letters = |place: Place| {
            let at = place.clamp(first, last).at - first.at;
            text[..at].chars().count()
        };
        Some((letters(start), letters(end), takes_break))
    }
}

/// RG-463 : devant la première rangée de chaque ligne. Une ligne coupée à l'écran n'a qu'un numéro.
fn paint_numbers(
    ui: &Ui,
    visible: Rect,
    frame: &Frame<'_>,
    shown: &[Shown],
    marked_line: Option<usize>,
) {
    for piece in shown.iter().filter(|shown| shown.piece.slice == 0) {
        let Some(row) = piece.galley.rows.first() else {
            continue;
        };
        let row = row.rect().translate(frame.text.min.to_vec2() + piece.text);
        // RG-581 : dans la marge, quel que soit le retrait de la ligne.
        let row = row.with_min_x(frame.text.left());
        let line = piece.piece.line;
        let visible = piece.clip(visible, frame.text.top());
        if marked_line == Some(line) {
            line_numbers::show_marked_number(ui, visible, row, line + 1);
        } else {
            line_numbers::show_number(ui, visible, row, line + 1);
        }
    }
}

/// RG-583 : les numéros d'un bloc de code, à partir de 1.
fn paint_code_numbers(
    ui: &Ui,
    visible: Rect,
    frame: &Frame<'_>,
    shown: &[Shown],
    editor: &NoteEditor,
    editing: &Editing,
) {
    let lines = editing.text().lines();
    // Le début du bloc : cherché une fois par bloc affiché.
    let mut start = None;
    for piece in shown.iter().filter(|shown| shown.piece.slice == 0) {
        let line = piece.piece.line;
        if !lines[line].kind().is_code() {
            start = None;
            continue;
        }
        if outline::starts_block(lines, line) {
            start = Some(line);
        } else if let Some(block) = editor.layout.scrolled_block(line) {
            start = Some(block.start);
        }
        let first = *start.get_or_insert_with(|| outline::block(lines, line).start);
        let Some(row) = piece.galley.rows.first() else {
            continue;
        };
        let row = row.rect().translate(frame.text.min.to_vec2() + piece.text);
        let fill = theme::tool_color(ui.visuals(), themes::CODE_FILL);
        let visible = piece.clip(visible, frame.text.top());
        line_numbers::show_small_number(ui, visible, row, line - first + 1, fill);
    }
}
