//! Le bloc « En-tête ».

use eframe::egui::{Id, Rect, Ui};

use super::{
    actions::{Action, Copy},
    field_messages::{JSON_MEMORY_PER_BYTE, json_messages},
};
use crate::{
    tools::jwt::{JwtTool, texts::Texts},
    ui::components::{
        block,
        block_buttons::{Clicks, lock_button},
        field_messages::large_warning,
        text_field::Options,
    },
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
            |ui| {
                toggles = lock_button(ui, texts.fields(), &texts.header, is_locked, true);
                clicks.copy_and_paste(ui, texts.fields(), &texts.header, can_copy);
            },
            |ui, title| {
                json_messages(ui, field, report, limit, texts);
                large_warning(ui, field, JSON_MEMORY_PER_BYTE, texts.fields());
                let options = Options {
                    is_bare: true,
                    has_numbers: true,
                    ..Options::new(id(), title, &texts.header, texts.fields(), limit)
                };
                actions.extend(field.show(ui, &options).map(Action::Header));
            },
        );
        if toggles {
            self.header.toggle_lock();
        }
        if clicks.apply(ui, &mut self.header, id()) {
            actions.push(Action::Copy(Copy::Header));
        }
    }
}
