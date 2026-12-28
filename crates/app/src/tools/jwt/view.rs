//! L'affichage de la page : le token à gauche, son JSON à droite.

use eframe::egui::{
    Align, Button, Frame, Id, Label, Layout, Margin, Panel, Rect, Ui, UiBuilder, WidgetInfo,
    accesskit::Role,
};
use egui_phosphor::regular as icons;

use super::{
    Action, Interruption, JwtTool, PASTE_LIMIT,
    analysis::{ContentKind, Field, JsonError, Part, Problem, Signature},
    dates::DateValue,
    field::{Options, TextField},
    layout::block,
    texts::{MEGABYTE, Texts},
};
use crate::messages;

/// RG-125 : RAM prise par un champ modifiable, mesurée au cadrage. Le token tient sur une ligne : il
/// en demande plus.
const MEMORY_PER_BYTE: usize = 260;
const TOKEN_MEMORY_PER_BYTE: usize = 380;

fn token_id() -> Id {
    Id::unique("jwt_token")
}

fn header_id() -> Id {
    Id::unique("jwt_header")
}

fn content_id() -> Id {
    Id::unique("jwt_content")
}

impl JwtTool {
    pub(super) fn show(&mut self, ui: &mut Ui, texts: &Texts, now: i64, actions: &mut Vec<Action>) {
        let area = ui.available_rect_before_wrap();
        ui.advance_cursor_after_rect(area);
        let [left, right] = self.columns.show(ui, Id::unique("jwt_columns"), area);
        let [top, bottom] = self.rows.show(ui, Id::unique("jwt_rows"), right);

        ui.scope_builder(UiBuilder::new().max_rect(left).id_salt("left"), |ui| {
            self.show_top(ui, texts, now, actions);
            let rest = ui.available_rect_before_wrap();
            self.show_token(ui, rest, texts, actions);
        });
        self.show_header(ui, top, texts, actions);
        self.show_content(ui, bottom, texts, now, actions);
    }

    /// Les états, et « Effacer la page » toujours visible à leur droite (RG-98).
    fn show_top(&mut self, ui: &mut Ui, texts: &Texts, now: i64, actions: &mut Vec<Action>) {
        ui.horizontal(|ui| {
            // Le bouton d'abord : les états ont la place qui reste.
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if icon_button(ui, icons::ERASER, &texts.clear, None, !self.is_empty()) {
                    let ctx = ui.ctx();
                    self.token.erase(ctx, token_id());
                    self.header.erase(ctx, header_id());
                    self.content.erase(ctx, content_id());
                    actions.push(Action::Clear);
                }
                ui.with_layout(Layout::top_down(Align::Min), |ui| {
                    self.show_states(ui, texts, now);
                });
            });
        });
    }

    /// RG-76, RG-78 : la signature et la validité dans le temps, chacune en toutes lettres.
    fn show_states(&self, ui: &mut Ui, texts: &Texts, now: i64) {
        ui.horizontal_wrapped(|ui| {
            // La ligne garde sa hauteur quand il n'y a rien à dire.
            ui.set_min_height(ui.spacing().interact_size.y);
            if self.is_empty() {
                ui.weak(&texts.empty_page);
                return;
            }
            if let Some(signature) = self.report.signature.filter(|_| self.is_known()) {
                let (icon, text) = match signature {
                    Signature::NotVerified => (icons::SEAL_QUESTION, &texts.signature_not_verified),
                    Signature::Unsigned => (icons::SEAL, &texts.unsigned),
                };
                state(ui, format!("{icon} {text}"));
                ui.add_space(8.0);
            }
            if let Some(validity) = self.validity(now) {
                let text = texts.validity(validity, now);
                state(ui, format!("{} {text}", icons::CLOCK));
            }
        });
    }

    fn show_token(&mut self, ui: &mut Ui, area: Rect, texts: &Texts, actions: &mut Vec<Action>) {
        let mut clicks = Clicks::default();
        let mut toggles = false;
        let can_copy = self.can_copy_token && !self.token.is_blank();
        let is_locked = self.token.is_locked();
        block(
            ui,
            area,
            &texts.token,
            |ui| toggles = lock_button(ui, texts, &texts.token, is_locked, true),
            |ui| clicks.copy_and_paste(ui, texts, &texts.token, can_copy),
            |ui, title| {
                bottom_messages(ui, self.has_token_messages(), |ui| {
                    self.token_messages(ui, texts, actions);
                });
                large_warning(ui, &self.token, TOKEN_MEMORY_PER_BYTE, texts);
                let options = Options {
                    id: token_id(),
                    title,
                    title_text: &texts.token,
                    read_only: false,
                    texts,
                    limit: PASTE_LIMIT,
                    has_numbers: false,
                    has_icons: false,
                    dates: &[],
                    describe_date: &|_| String::new(),
                };
                actions.extend(self.token.show(ui, &options).map(Action::Token));
            },
        );
        if toggles {
            self.token.toggle_lock();
        }
        clicks.apply(ui, &mut self.token, token_id());
    }

    fn has_token_messages(&self) -> bool {
        self.is_slow()
            || self.interruption.is_some()
            || self.token.too_long
            || self.report.problem.is_some()
            || self.is_out_of_date()
    }

    /// RG-93 : le token ne suit pas encore le JSON.
    fn is_out_of_date(&self) -> bool {
        self.is_known() && !self.report.up_to_date && !self.token.is_blank()
    }

    fn token_messages(&self, ui: &mut Ui, texts: &Texts, actions: &mut Vec<Action>) {
        if self.is_slow() {
            ui.horizontal(|ui| {
                ui.label(&texts.computing);
                if ui.button(&texts.cancel).clicked() {
                    actions.push(Action::Cancel);
                }
            });
        }
        if let Some(interruption) = self.interruption {
            match interruption {
                Interruption::Cancelled => messages::warning(ui, &texts.cancelled),
                Interruption::Crashed => messages::error(ui, &texts.crashed),
            }
            if ui.button(&texts.update).clicked() {
                actions.push(Action::Update);
            }
        }
        too_long_message(ui, &self.token, texts);
        if self.is_known()
            && let Some(problem) = self.report.problem
        {
            messages::error(ui, &problem_text(problem, texts));
        }
        if self.is_out_of_date() {
            messages::warning(ui, &texts.out_of_date);
        }
    }

    fn show_header(&mut self, ui: &mut Ui, area: Rect, texts: &Texts, actions: &mut Vec<Action>) {
        let mut clicks = Clicks::default();
        let mut toggles = false;
        let can_copy = !self.header.is_blank();
        let is_locked = self.header.is_locked();
        let field = &mut self.header;
        let report = &self.report.header;
        block(
            ui,
            area,
            &texts.header,
            |ui| toggles = lock_button(ui, texts, &texts.header, is_locked, true),
            |ui| clicks.copy_and_paste(ui, texts, &texts.header, can_copy),
            |ui, title| {
                json_messages(ui, field, report, texts);
                large_warning(ui, field, MEMORY_PER_BYTE, texts);
                let options = Options {
                    id: header_id(),
                    title,
                    title_text: &texts.header,
                    read_only: false,
                    texts,
                    limit: PASTE_LIMIT,
                    has_numbers: true,
                    has_icons: false,
                    dates: &[],
                    describe_date: &|_| String::new(),
                };
                actions.extend(field.show(ui, &options).map(Action::Header));
            },
        );
        if toggles {
            self.header.toggle_lock();
        }
        clicks.apply(ui, &mut self.header, header_id());
    }

    fn show_content(
        &mut self,
        ui: &mut Ui,
        area: Rect,
        texts: &Texts,
        now: i64,
        actions: &mut Vec<Action>,
    ) {
        let mut clicks = Clicks::default();
        let mut toggles = false;
        let mut formats = false;
        let can_copy = !self.content.is_blank();
        let kind = self.kind;
        // RG-72 : ce qui n'est pas du JSON ne se modifie pas.
        let is_json = kind == ContentKind::Json;
        let is_locked = !is_json || self.content.is_locked();
        let field = &mut self.content;
        let report = &self.report.content;
        block(
            ui,
            area,
            &texts.content,
            |ui| toggles = lock_button(ui, texts, &texts.content, is_locked, is_json),
            |ui| {
                clicks.copy_and_paste(ui, texts, &texts.content, can_copy);
                formats = icon_button(ui, icons::BRACKETS_CURLY, &texts.format, None, true);
            },
            |ui, title| {
                json_messages(ui, field, report, texts);
                match kind {
                    ContentKind::Json => large_warning(ui, field, MEMORY_PER_BYTE, texts),
                    ContentKind::Text => messages::info(ui, &texts.not_json),
                    ContentKind::Binary(size) => {
                        let text = texts.binary.replace("{size}", &texts.size(size));
                        messages::info(ui, &text);
                    }
                    ContentKind::Encrypted => messages::info(ui, &texts.encrypted),
                }
                let describe = |value: DateValue| texts.date_value(value, now);
                let options = Options {
                    id: content_id(),
                    title,
                    title_text: &texts.content,
                    read_only: !is_json,
                    texts,
                    limit: PASTE_LIMIT,
                    has_numbers: true,
                    has_icons: true,
                    dates: &report.dates,
                    describe_date: &describe,
                };
                actions.extend(field.show(ui, &options).map(Action::Content));
            },
        );
        if formats {
            actions.push(Action::Format);
        }
        if toggles {
            self.content.toggle_lock();
        }
        clicks.apply(ui, &mut self.content, content_id());
    }
}

/// Un état passe entier à la ligne si la place manque, sans être coupé.
fn state(ui: &mut Ui, text: String) {
    ui.add(Label::new(text).extend());
}

/// Sous le champ, qui prend la place restante au-dessus.
fn bottom_messages(ui: &mut Ui, has_messages: bool, add: impl FnOnce(&mut Ui)) {
    if has_messages {
        Panel::bottom("messages")
            .frame(Frame::NONE.inner_margin(Margin {
                top: 6,
                ..Margin::ZERO
            }))
            .show_separator_line(false)
            .show(ui, add);
    }
}

/// RG-71, RG-93 : ce qui ne va pas dans un JSON, sans jamais le citer (RG-15).
fn json_messages(ui: &mut Ui, field: &TextField, report: &Field, texts: &Texts) {
    let has_messages = field.too_long || report.error.is_some() || report.duplicate.is_some();
    bottom_messages(ui, has_messages, |ui| {
        too_long_message(ui, field, texts);
        match report.error {
            Some(JsonError::At(position)) => {
                let text = texts
                    .json_error
                    .replace("{line}", &position.line.to_string());
                messages::error(ui, &text.replace("{column}", &position.column.to_string()));
            }
            Some(JsonError::NotAnObject) => messages::error(ui, &texts.not_an_object),
            None => {}
        }
        if let Some((first, second)) = report.duplicate {
            let text = texts.duplicate.replace("{first}", &first.to_string());
            messages::warning(ui, &text.replace("{second}", &second.to_string()));
        }
    });
}

/// RG-100
fn too_long_message(ui: &mut Ui, field: &TextField, texts: &Texts) {
    if field.too_long {
        let limit = texts.size(PASTE_LIMIT);
        messages::error(ui, &texts.too_long.replace("{limit}", &limit));
    }
}

/// RG-125 : au-dessus d'un gros texte, ce que coûte sa modification. Le choix est au cadenas.
fn large_warning(ui: &mut Ui, field: &TextField, memory_per_byte: usize, texts: &Texts) {
    if !field.is_large() {
        return;
    }
    let size = field.text().len();
    // Arrondi à 10 Mo : ce n'est qu'une estimation.
    let step = 10 * MEGABYTE;
    let memory = (size * memory_per_byte).div_ceil(step) * step;
    let text = texts.large.replace("{size}", &texts.size(size));
    messages::warning(ui, &text.replace("{memory}", &texts.size(memory)));
}

fn problem_text(problem: Problem, texts: &Texts) -> String {
    match problem {
        Problem::PartCount(count) => texts.part_count.replace("{count}", &count.to_string()),
        Problem::NotBase64(Part::Header) => texts.header_not_base64.clone(),
        Problem::NotBase64(Part::Content) => texts.content_not_base64.clone(),
        Problem::NotBase64(Part::Signature) => texts.signature_not_base64.clone(),
        Problem::HeaderNotText => texts.header_not_text.clone(),
    }
}

/// « Copier » et « Coller » d'un bloc, cliqués ou non pendant cette image.
#[derive(Default)]
struct Clicks {
    copy: bool,
    paste: bool,
}

impl Clicks {
    fn copy_and_paste(&mut self, ui: &mut Ui, texts: &Texts, block: &str, can_copy: bool) {
        self.copy = icon_button(ui, icons::COPY, &texts.copy, Some(block), can_copy);
        self.paste = icon_button(ui, icons::CLIPBOARD_TEXT, &texts.replace, Some(block), true);
    }

    fn apply(&self, ui: &Ui, field: &mut TextField, id: Id) {
        if self.copy {
            // RG-153 : exactement ce qui est affiché.
            ui.copy_text(field.text().to_owned());
        }
        if self.paste {
            field.ask_replacement(ui, id);
        }
    }
}

/// RG-150
fn lock_button(ui: &mut Ui, texts: &Texts, block: &str, is_locked: bool, is_enabled: bool) -> bool {
    let (icon, text) = if is_locked {
        (icons::LOCK_SIMPLE, &texts.locked)
    } else {
        (icons::LOCK_SIMPLE_OPEN, &texts.unlocked)
    };
    icon_button(ui, icon, text, Some(block), is_enabled)
}

/// RG-151 : une icône, et son nom au survol. Le bloc distingue deux boutons du même nom pour un
/// lecteur d'écran.
fn icon_button(ui: &mut Ui, icon: &str, text: &str, block: Option<&str>, is_enabled: bool) -> bool {
    let response = ui.add_enabled(is_enabled, Button::new(icon).small());
    let name = match block {
        Some(block) => format!("{text} : {block}"),
        None => text.to_owned(),
    };
    response.widget_info(|| WidgetInfo::labeled(Role::Button, is_enabled, &name));
    response.on_hover_text(text).clicked()
}
