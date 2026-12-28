//! Le bloc « En-tête ».

use eframe::egui::{Id, Rect, Ui};

use super::{
    actions::{Action, Copy},
    block_buttons::{Clicks, lock_button},
    field_messages::{JSON_MEMORY_PER_BYTE, json_messages, large_warning},
    text_field::Options,
};
use crate::{
    tools::jwt::{JwtTool, texts::Texts},
    ui::components::block,
};

pub(super) fn id() -> Id {
    Id::unique("jwt_header")
}

impl JwtTool {
    pub(super) fn show_header(
        &mut self,
        ui: &mut Ui,
        area: Rect,
        texts: &Texts,
        actions: &mut Vec<Action>,
    ) {
        let mut clicks = Clicks::default();
        let limit = self.settings.text_limit();
        let mut toggles = false;
        let can_copy = !self.header.is_blank();
        let is_locked = self.header.is_locked();
        let field = &mut self.header;
        let report = &self.report.header;
        block::show(
            ui,
            area,
            &texts.header,
            |ui| toggles = lock_button(ui, texts, &texts.header, is_locked, true),
            |ui| clicks.copy_and_paste(ui, texts, &texts.header, can_copy),
            |ui, title| {
                json_messages(ui, field, report, limit, texts);
                large_warning(ui, field, JSON_MEMORY_PER_BYTE, texts);
                let options = Options {
                    id: id(),
                    title,
                    title_text: &texts.header,
                    read_only: false,
                    texts,
                    limit,
                    has_numbers: true,
                    has_icons: false,
                    is_masked: false,
                    summary: None,
                    dates: &[],
                    describe_date: &|_| String::new(),
                    keeps_previous: false,
                };
                actions.extend(field.show(ui, &options).map(Action::Header));
            },
        );
        if toggles {
            self.header.toggle_lock();
        }
        clicks.apply(ui, &mut self.header, id(), Copy::Header, actions);
    }
}
