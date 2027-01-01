//! Ce qui se clique dans la note, à côté du texte : la flèche d'un accordéon et ses trois boutons, la
//! case d'une tâche, l'en-tête et la dernière rangée d'un bloc de code (RG-337, RG-339, RG-384, RG-392, RG-671).

use eframe::egui::{
    Align2, CursorIcon, FontId, Id, Painter, Popup, Pos2, Rect, Response, Sense, Stroke, TextStyle,
    Ui, WidgetInfo, accesskit::Role, pos2, vec2,
};
use egui_phosphor::regular as icons;

use super::{
    Frame, NoteEditor,
    card_frames::left_of,
    line_layout::{LineLayout, Piece},
    line_room::{
        CARD_GAP, CODE_FOOTER, CODE_HEADER, CODE_MARGIN, ROW_PADDING, TASK_MARGIN, TITLE_BAR_SPACE,
        TITLE_BUTTONS, TITLE_MARGIN, TITLE_RIGHT,
    },
    scroll::Shown,
    scroll_bar::Bar,
};
use crate::{
    core::code_colors::CodeLanguage,
    tools::notepad::{
        domain::{
            editing::{Direction, Editing},
            text::{
                block_height::BlockHeight, code_indent::CodeIndent, line_kind::LineKind, outline,
                visible_lines,
            },
        },
        texts::Texts,
        ui::formatting_bar::language_menu,
    },
    ui::components::buttons::checkbox::Checkbox,
};

/// RG-392 : la flèche prend 30 pixels sur les 36 de la marge.
const ARROW_WIDTH: f32 = 30.0;
/// RG-392 : la hauteur d'un titre ou d'une tâche d'une seule rangée.
const ROW: f32 = 28.0;
const ICON: f32 = 16.0;
const RADIUS: f32 = 4.0;
const QUOTE_BAR: f32 = 3.0;
const TITLE_BAR: f32 = 1.0;
const BULLET_RADIUS: f32 = 2.5;
/// Une case devant son texte, et l'écart entre les deux.
const CHOICE: f32 = 22.0;
const CHOICE_GAP: f32 = 6.0;

/// L'effet d'un clic. Un numéro est celui d'une ligne de la note.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LineAction {
    Fold(usize),
    Move(usize, Direction),
    Remove(usize),
    ToggleDone(usize),
    CopyCode(usize),
    Enlarge(usize),
    /// RG-671
    Expand(usize),
    PickHeight(usize),
    SetHeight(usize, BlockHeight),
    /// RG-676
    SetReducing(usize, bool),
    /// RG-425 : ouvre le menu, puis le choix.
    PickLanguage(usize),
    SetLanguage(usize, CodeLanguage),
    /// RG-441
    PickIndent(usize),
    SetIndent(usize, CodeIndent),
    /// RG-442
    FormatJson(usize),
}

/// RG-396 : l'accordéon déplacé par un clic. Tant que la souris ne bouge pas, un autre clic le déplace
/// encore, même si autre chose est passé dessous.
#[derive(Clone, Copy)]
pub struct HeldMove {
    pub line: usize,
    pub direction: Direction,
    pub pointer: Pos2,
}

struct LineButton {
    action: LineAction,
    rect: Rect,
    look: Look,
    is_enabled: bool,
    is_hovered: bool,
    is_clicked: bool,
}

enum Look {
    Icon(&'static str),
    Checkbox(bool),
    Text(String),
    /// Une case et son texte.
    Choice(bool, String),
}

pub struct LineButtons {
    buttons: Vec<LineButton>,
    /// RG-425
    chosen: Option<LineAction>,
    is_menu_open: bool,
    /// RG-669 : la barre de chaque bloc qui défile, qui n'est pas au texte non plus.
    bars: Vec<Bar>,
    /// RG-686
    zoom: f32,
    across: f32,
}

impl LineButtons {
    /// Les place, et regarde ce que fait la souris.
    pub fn new(
        ui: &Ui,
        area: Rect,
        frame: &Frame<'_>,
        shown: &[Shown],
        editor: &NoteEditor,
        editing: &Editing,
        bars: Vec<Bar>,
    ) -> Self {
        let mut buttons = Self {
            buttons: Vec::new(),
            chosen: None,
            is_menu_open: false,
            bars,
            zoom: frame.zoom,
            across: frame.across,
        };
        if editing.is_code_only() {
            return buttons;
        }
        let pointer = ui.input(|input| input.pointer.latest_pos());
        let lines = editing.text().lines();
        for (at, shown_piece) in shown.iter().enumerate() {
            let line = shown_piece.piece.line;
            let row = Row::new(frame, shown_piece, editor, editing);
            let texts = frame.texts;
            let is_first = shown_piece.piece.slice == 0;
            match lines[line].kind() {
                LineKind::Accordion(accordion) if is_first => {
                    let title = lines[line].text();
                    let is_open = accordion.is_open;
                    let name = texts.fold(is_open, title);
                    let icon = if is_open {
                        icons::CARET_DOWN
                    } else {
                        icons::CARET_RIGHT
                    };
                    let rect = Rect::from_min_size(
                        row.rect.min,
                        vec2(ARROW_WIDTH * frame.across, row.rect.height()),
                    );
                    buttons.add(
                        ui,
                        area,
                        LineAction::Fold(line),
                        rect,
                        Look::Icon(icon),
                        &name,
                        true,
                    );
                    let is_over = pointer.is_some_and(|pointer| row.rect.contains(pointer));
                    let is_held = editor.held_move.is_some_and(|held| held.line == line);
                    if is_held || (is_over && editor.held_move.is_none()) {
                        buttons.add_title_buttons(ui, area, &row, line, editing, texts);
                    }
                }
                LineKind::Task { is_done } if is_first => {
                    let rect = Rect::from_min_size(
                        row.rect.min,
                        vec2(TASK_MARGIN * frame.across, ROW * frame.zoom),
                    );
                    let look = Look::Checkbox(*is_done);
                    let name = lines[line].text();
                    buttons.add(
                        ui,
                        area,
                        LineAction::ToggleDone(line),
                        rect,
                        look,
                        name,
                        true,
                    );
                }
                LineKind::Code(_) => {
                    let piece = shown_piece.piece;
                    if starts_shown_block(editor, editing, piece) {
                        buttons.add_code_header(ui, area, &row, line, editing, texts);
                    }
                    let is_last = match editor.layout.scrolled_block(line) {
                        Some(_) => editor.layout.is_last_part(piece),
                        None => {
                            outline::block_end(lines, line) == line + 1
                                && shown.get(at + 1).is_none_or(|next| next.piece.line != line)
                        }
                    };
                    if is_last {
                        buttons.add_code_footer(
                            ui,
                            area,
                            &row,
                            line,
                            editing,
                            texts,
                            &editor.layout,
                        );
                    }
                }
                _ => {}
            }
        }
        buttons
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "chacun décrit une partie du bouton"
    )]
    fn add(
        &mut self,
        ui: &Ui,
        area: Rect,
        action: LineAction,
        rect: Rect,
        look: Look,
        name: &str,
        is_enabled: bool,
    ) -> Option<Response> {
        // Rien ne dépasse sur la barre ni sous la note.
        let visible = rect.intersect(area);
        if !visible.is_positive() {
            return None;
        }
        let sense = if is_enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let mut response = ui.interact(visible, Id::unique(("notepad_line", action)), sense);
        response.widget_info(|| match look {
            Look::Checkbox(is_done) => WidgetInfo::selected(Role::CheckBox, true, is_done, name),
            Look::Choice(is_checked, _) => {
                WidgetInfo::selected(Role::CheckBox, true, is_checked, name)
            }
            _ => WidgetInfo::labeled(Role::Button, is_enabled, name),
        });
        if matches!(look, Look::Icon(_)) {
            response = response.on_hover_text(name);
        }
        if is_enabled {
            response = response.on_hover_cursor(CursorIcon::PointingHand);
        }
        self.buttons.push(LineButton {
            action,
            rect,
            look,
            is_enabled,
            is_hovered: response.hovered(),
            is_clicked: response.clicked(),
        });
        Some(response)
    }

    /// RG-384, RG-385
    fn add_title_buttons(
        &mut self,
        ui: &Ui,
        area: Rect,
        row: &Row,
        line: usize,
        editing: &Editing,
        texts: &Texts,
    ) {
        let left = row.rect.right() - TITLE_BUTTONS * self.across;
        for (at, (action, icon, name, is_enabled)) in [
            (
                LineAction::Move(line, Direction::Up),
                icons::ARROW_UP,
                &texts.move_up,
                editing.can_move(line, Direction::Up),
            ),
            (
                LineAction::Move(line, Direction::Down),
                icons::ARROW_DOWN,
                &texts.move_down,
                editing.can_move(line, Direction::Down),
            ),
            (LineAction::Remove(line), icons::TRASH, &texts.remove, true),
        ]
        .into_iter()
        .enumerate()
        {
            let min = pos2(left + ROW * self.across * at as f32, row.rect.top());
            let rect = Rect::from_min_size(min, vec2(ROW * self.across, ROW * self.zoom));
            self.add(ui, area, action, rect, Look::Icon(icon), name, is_enabled);
        }
    }

    /// RG-345, RG-346
    fn add_code_header(
        &mut self,
        ui: &Ui,
        area: Rect,
        row: &Row,
        line: usize,
        editing: &Editing,
        texts: &Texts,
    ) {
        self.add_language(ui, area, row, line, editing, texts);
        let mut right = row.rect.right();
        let is_json = editing.language(line) == Some(CodeLanguage::Json);
        let format = (LineAction::FormatJson(line), &texts.format_json);
        for (action, name) in [
            (LineAction::Enlarge(line), &texts.common().enlarge),
            (LineAction::CopyCode(line), &texts.fields().copy),
        ]
        .into_iter()
        .chain(is_json.then_some(format))
        {
            let look = Look::Text(name.clone());
            let width = width(ui, name) + 2.0 * CODE_MARGIN * self.across;
            let min = pos2(right - width, row.header);
            let rect = Rect::from_min_size(min, vec2(width, CODE_HEADER * self.zoom));
            self.add(ui, area, action, rect, look, name, true);
            right -= width;
        }
        self.add_indent(ui, area, row, line, right, editing, texts);
    }

    /// RG-441 : à gauche des autres boutons.
    #[expect(
        clippy::too_many_arguments,
        reason = "chacun décrit une partie du bouton"
    )]
    fn add_indent(
        &mut self,
        ui: &Ui,
        area: Rect,
        row: &Row,
        line: usize,
        right: f32,
        editing: &Editing,
        texts: &Texts,
    ) {
        let current = editing.indent(line);
        let label = language_menu::indent_label(current, texts);
        let width = width(ui, &label) + 2.0 * CODE_MARGIN * self.across;
        let min = pos2(right - width, row.header);
        let rect = Rect::from_min_size(min, vec2(width, CODE_HEADER * self.zoom));
        let action = LineAction::PickIndent(line);
        let look = Look::Text(label.clone());
        let button = self.add(ui, area, action, rect, look, &label, true);
        let Some(button) = button else { return };
        if let Some(indent) = language_menu::show_indents(ui, &button, texts, current) {
            self.chosen = Some(LineAction::SetIndent(line, indent));
        }
        self.is_menu_open |= Popup::menu(&button).is_open();
    }

    /// RG-425 : à gauche de l'en-tête.
    fn add_language(
        &mut self,
        ui: &Ui,
        area: Rect,
        row: &Row,
        line: usize,
        editing: &Editing,
        texts: &Texts,
    ) {
        let label = language_menu::label(editing.text().lines(), line, texts);
        let name = format!("{} : {label}", texts.language_of_block);
        let size = vec2(
            width(ui, &label) + 2.0 * CODE_MARGIN * self.across,
            CODE_HEADER * self.zoom,
        );
        let rect = Rect::from_min_size(pos2(row.rect.left(), row.header), size);
        let action = LineAction::PickLanguage(line);
        let button = self.add(ui, area, action, rect, Look::Text(label), &name, true);
        let Some(button) = button else { return };
        let current = editing.language(line);
        if let Some(language) = language_menu::show(ui, &button, false, texts, current) {
            self.chosen = Some(LineAction::SetLanguage(line, language));
        }
        self.is_menu_open |= Popup::menu(&button).is_open();
    }

    /// RG-671, RG-676 : sous la dernière ligne affichée d'un long bloc.
    #[expect(clippy::too_many_arguments, reason = "tout ce qui change cette rangée")]
    fn add_code_footer(
        &mut self,
        ui: &Ui,
        area: Rect,
        row: &Row,
        line: usize,
        editing: &Editing,
        texts: &Texts,
        layout: &LineLayout,
    ) {
        let Some(block) = layout.long_block(line) else {
            return;
        };
        let (lines, start) = (editing.text().lines(), block.lines.start);
        let mut left = row.rect.left();
        let (zoom, across) = (self.zoom, self.across);
        let mut next = |label: &str, extra: f32| {
            let padding = 2.0 * CODE_MARGIN * across + extra * zoom;
            let size = vec2(width(ui, label) + padding, CODE_FOOTER * zoom);
            let rect = Rect::from_min_size(pos2(left, row.text_bottom), size);
            left += size.x;
            rect
        };
        if !block.is_whole {
            let default = editing.text().short_block();
            let height = visible_lines::block_height(lines, start, default);
            let label = language_menu::height_label(height, texts);
            let (rect, look) = (next(&label, 0.0), Look::Text(label.clone()));
            let action = LineAction::PickHeight(start);
            let button = self.add(ui, area, action, rect, look, &label, true);
            if let Some(button) = button {
                if let Some(height) = language_menu::show_heights(ui, &button, texts, height) {
                    self.chosen = Some(LineAction::SetHeight(start, height));
                }
                self.is_menu_open |= Popup::menu(&button).is_open();
            }
        }
        let name = if block.is_whole {
            texts.show_fewer.clone()
        } else {
            texts.show_lines(block.lines.len())
        };
        let (rect, look) = (next(&name, 0.0), Look::Text(name.clone()));
        self.add(ui, area, LineAction::Expand(start), rect, look, &name, true);
        let reduces = visible_lines::reduces(lines, start);
        let name = &texts.reduces_block;
        let (rect, look) = (next(name, CHOICE), Look::Choice(reduces, name.clone()));
        let action = LineAction::SetReducing(start, !reduces);
        self.add(ui, area, action, rect, look, name, true);
    }

    pub fn contains(&self, pointer: Pos2) -> bool {
        self.buttons
            .iter()
            .any(|button| button.rect.contains(pointer))
            || self.bars.iter().any(|bar| bar.place.contains(pointer))
    }

    pub fn clicked(&self) -> Option<LineAction> {
        let clicked = self.buttons.iter().find(|button| button.is_clicked);
        self.chosen.or(clicked.map(|button| button.action))
    }

    pub fn is_menu_open(&self) -> bool {
        self.is_menu_open
    }

    pub fn paint(&self, ui: &Ui, painter: &Painter) {
        let visuals = ui.visuals();
        for bar in &self.bars {
            bar.paint(painter);
        }
        for button in &self.buttons {
            let color = if !button.is_enabled {
                visuals.weak_text_color().gamma_multiply(0.4)
            } else if button.is_hovered {
                visuals.strong_text_color()
            } else {
                visuals.weak_text_color()
            };
            let rect = button.rect;
            match &button.look {
                Look::Icon(icon) => {
                    if button.is_hovered && button.is_enabled {
                        painter.rect_filled(rect, RADIUS, visuals.faint_bg_color);
                    }
                    let top = rect.with_max_y(rect.top() + (ROW * self.zoom).min(rect.height()));
                    let font = FontId::proportional(ICON * self.zoom);
                    painter.text(top.center(), Align2::CENTER_CENTER, icon, font, color);
                }
                Look::Checkbox(is_done) => {
                    let checkbox = Checkbox {
                        is_checked: *is_done,
                        is_hovered: button.is_hovered,
                        is_enabled: button.is_enabled,
                    };
                    checkbox.paint_zoomed(painter, visuals, rect, self.zoom);
                }
                Look::Text(text) => {
                    let font = TextStyle::Small.resolve(ui.style());
                    painter.text(rect.center(), Align2::CENTER_CENTER, text, font, color);
                }
                Look::Choice(is_checked, text) => {
                    let checkbox = Checkbox {
                        is_checked: *is_checked,
                        is_hovered: button.is_hovered,
                        is_enabled: button.is_enabled,
                    };
                    let left = rect.left() + CODE_MARGIN * self.across;
                    let zone = rect
                        .with_min_x(left)
                        .with_max_x(left + (CHOICE - CHOICE_GAP) * self.zoom);
                    checkbox.paint_zoomed(painter, visuals, zone, self.zoom);
                    let font = TextStyle::Small.resolve(ui.style());
                    let place = pos2(left + CHOICE * self.zoom, rect.center().y);
                    painter.text(place, Align2::LEFT_CENTER, text, font, color);
                }
            }
        }
    }
}

/// La première ligne affichée d'un bloc porte son en-tête.
fn starts_shown_block(editor: &NoteEditor, editing: &Editing, piece: Piece) -> bool {
    match editor.layout.scrolled_block(piece.line) {
        Some(_) => editor.layout.is_first_part(piece),
        None => piece.slice == 0 && outline::starts_block(editing.text().lines(), piece.line),
    }
}

/// Une ligne à l'écran.
struct Row {
    /// Avec sa flèche, sa case ou sa puce, jusqu'au bord droit de son cadre.
    rect: Rect,
    /// Le haut de l'en-tête d'un bloc de code.
    header: f32,
    text_bottom: f32,
}

impl Row {
    fn new(frame: &Frame<'_>, shown: &Shown, editor: &NoteEditor, editing: &Editing) -> Self {
        let line = shown.piece.line;
        let room = editor.layout.room(line);
        let is_code = editing.text().line(line).kind().is_code();
        let right = if is_code {
            room.right - CODE_MARGIN * frame.across
        } else {
            (room.right - TITLE_RIGHT * frame.across).max(0.0)
        };
        let origin = frame.text.min;
        let top = origin.y + shown.text.y - ROW_PADDING * frame.zoom;
        let text_bottom = match shown.part {
            Some((_, bottom)) => origin.y + bottom,
            None => origin.y + shown.text.y + shown.galley.size().y + ROW_PADDING * frame.zoom,
        };
        let left = origin.x + left_of(&editor.layout, editing.text(), line);
        Self {
            rect: Rect::from_min_max(
                pos2(left, top),
                pos2(
                    frame.text.right() - right,
                    text_bottom.max(top + ROW * frame.zoom),
                ),
            ),
            header: origin.y + shown.top + CARD_GAP * frame.zoom,
            text_bottom,
        }
    }
}

fn width(ui: &Ui, text: &str) -> f32 {
    let font = TextStyle::Small.resolve(ui.style());
    let color = ui.visuals().text_color();
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, color);
    galley.size().x
}

/// Ce qui se lit à côté du texte, sans se cliquer : la puce, « Titre » dans un titre vide, le nombre de
/// lignes d'un accordéon replié ou d'un bloc de code.
pub fn paint_marks(
    ui: &Ui,
    painter: &Painter,
    frame: &Frame<'_>,
    shown: &[Shown],
    editor: &NoteEditor,
    editing: &Editing,
) {
    if editing.is_code_only() {
        return;
    }
    let (zoom, across) = (frame.zoom, frame.across);
    let lines = editing.text().lines();
    let visuals = ui.visuals();
    let weak = visuals.weak_text_color();
    let small = TextStyle::Small.resolve(ui.style());
    // RG-438 : une barre à gauche, sans coupure entre deux lignes d'une même citation.
    let is_quote = |line: usize| lines.get(line).map(|line| line.kind()) == Some(&LineKind::Quote);
    for piece in shown {
        let line = piece.piece.line;
        // RG-690 : sous la dernière rangée du titre, jusqu'au bord de ce qui le contient.
        if editor.layout.has_bar(line) && editor.layout.is_last_of_line(piece.piece) {
            let origin = frame.text.min + piece.text;
            let right = frame.text.right() - editor.layout.room(line).right;
            let y = origin.y + piece.galley.size().y + TITLE_BAR_SPACE * zoom / 2.0;
            let color = visuals.widgets.noninteractive.bg_stroke.color;
            let bar = Stroke::new(TITLE_BAR, color);
            painter.hline(origin.x..=right, y, bar);
        }
        if is_quote(line) {
            let origin = frame.text.min;
            let left = origin.x + piece.text.x - super::line_room::QUOTE_MARGIN * across;
            // fix-0004 : sous la dernière ligne, la place d'un cadre qui se ferme n'est pas à la citation.
            let continues = is_quote(line + 1) && editor.layout.room(line).below == 0.0;
            let bottom = if continues {
                piece.bottom
            } else {
                piece.bottom.min(piece.text.y + piece.galley.size().y)
            };
            let min = pos2(left, origin.y + piece.top);
            let max = pos2(left + QUOTE_BAR * zoom, origin.y + bottom);
            painter.rect_filled(
                Rect::from_min_max(min, max),
                0.0,
                visuals.window_stroke.color,
            );
        }
    }
    for piece in shown {
        let line = piece.piece.line;
        let starts_block =
            lines[line].kind().is_code() && starts_shown_block(editor, editing, piece.piece);
        if piece.piece.slice != 0 && !starts_block {
            continue;
        }
        let row = Row::new(frame, piece, editor, editing);
        let middle = row.rect.top() + ROW * zoom / 2.0;
        match lines[line].kind() {
            LineKind::Bullet => {
                let first_row = piece.galley.rows.first().map_or(0.0, |row| row.height());
                let center = pos2(
                    row.rect.left() + super::line_room::BULLET_MARGIN * across / 2.0,
                    frame.text.top() + piece.text.y + first_row / 2.0,
                );
                painter.circle_filled(center, BULLET_RADIUS * zoom, visuals.text_color());
            }
            LineKind::Accordion(accordion) => {
                if lines[line].text().is_empty() {
                    let font = TextStyle::Body.resolve(ui.style());
                    let place = pos2(row.rect.left() + TITLE_MARGIN * across, middle);
                    let hint = &frame.texts.empty_title;
                    painter.text(place, Align2::LEFT_CENTER, hint, font, weak);
                }
                if !accordion.is_open {
                    let count = outline::element(lines, line).len() - 1;
                    let place = pos2(row.rect.right() - TITLE_BUTTONS * across, middle);
                    let count = frame.texts.lines(count);
                    painter.text(place, Align2::RIGHT_CENTER, count, small.clone(), weak);
                }
            }
            LineKind::Code(_) if starts_block => {
                let language = width(ui, &language_menu::label(lines, line, frame.texts));
                let count = frame.texts.lines(outline::block(lines, line).len());
                let place = pos2(
                    row.rect.left() + language + 3.0 * CODE_MARGIN * across,
                    row.header + CODE_HEADER * zoom / 2.0,
                );
                painter.text(place, Align2::LEFT_CENTER, count, small.clone(), weak);
                let y = row.header + CODE_HEADER * zoom;
                painter.hline(row.rect.x_range(), y, visuals.window_stroke);
            }
            _ => {}
        }
    }
}
