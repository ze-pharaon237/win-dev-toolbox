//! Le bloc « Contenu ».

use eframe::egui::{Id, Rect, Ui};
use egui_phosphor::regular as icons;

use super::{
    actions::{Action, Copy},
    block_buttons::{Clicks, lock_button},
    dates_menu,
    field_messages::{JSON_MEMORY_PER_BYTE, json_messages, large_warning},
    text_field::Options,
};
use crate::{
    tools::jwt::{
        JwtTool,
        domain::{analysis::ContentKind, dates::DateValue},
        texts::Texts,
    },
    ui::components::{block, icon_button, message},
};

pub(super) fn id() -> Id {
    Id::unique("jwt_content")
}

impl JwtTool {
    pub(super) fn show_content(
        &mut self,
        ui: &mut Ui,
        area: Rect,
        texts: &Texts,
        now: i64,
        actions: &mut Vec<Action>,
    ) {
        let mut clicks = Clicks::default();
        let limit = self.settings.text_limit();
        let mut toggles = false;
        let mut formats = false;
        let mut lifetime = None;
        let can_copy = !self.content.is_blank();
        let kind = self.kind;
        // RG-72 : ce qui n'est pas du JSON ne se modifie pas.
        let is_json = kind == ContentKind::Json;
        let is_locked = !is_json || self.content.is_locked();
        let can_date = is_json && self.report.content.error.is_none();
        let field = &mut self.content;
        let report = &self.report.content;
        block::show(
            ui,
            area,
            &texts.content,
            |ui| toggles = lock_button(ui, texts, &texts.content, is_locked, is_json),
            |ui| {
                clicks.copy_and_paste(ui, texts, &texts.content, can_copy);
                formats = icon_button::show(ui, icons::BRACKETS_CURLY, &texts.format, None, true);
                lifetime = dates_menu::show(ui, texts, can_date);
            },
            |ui, title| {
                json_messages(ui, field, report, limit, texts);
                match kind {
                    ContentKind::Json => large_warning(ui, field, JSON_MEMORY_PER_BYTE, texts),
                    ContentKind::Text => message::info(ui, &texts.not_json),
                    ContentKind::Binary(size) => {
                        let text = texts.binary.replace("{size}", &texts.size(size));
                        message::info(ui, &text);
                    }
                    ContentKind::Encrypted => message::info(ui, &texts.encrypted),
                }
                let describe = |value: DateValue| texts.date_value(value, now);
                let options = Options {
                    id: id(),
                    title,
                    title_text: &texts.content,
                    read_only: !is_json,
                    texts,
                    limit,
                    has_numbers: true,
                    has_icons: true,
                    is_masked: false,
                    summary: None,
                    dates: &report.dates,
                    describe_date: &describe,
                    keeps_previous: false,
                };
                actions.extend(field.show(ui, &options).map(Action::Content));
            },
        );
        actions.extend(lifetime.map(Action::Lifetime));
        if formats {
            actions.push(Action::Format);
        }
        if toggles {
            self.content.toggle_lock();
        }
        clicks.apply(ui, &mut self.content, id(), Copy::Content, actions);
    }
}
