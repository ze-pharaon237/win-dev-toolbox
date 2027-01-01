//! Le bloc « En-tête ».

use eframe::egui::{Id, Rect, RichText, Ui};
use egui_phosphor::regular as icons;

use super::field_messages::json_messages;
use crate::{
    tools::jwt::{
        JwtTool,
        texts::Texts,
        themes,
        ui::actions::{Action, Copy},
    },
    ui::{
        components::{
            block,
            buttons::{
                block_buttons::{Clicks, lock_button},
                icon_button,
            },
            messages::field_messages::large_warning,
            text_field::{Colors, Options},
        },
        theme,
    },
};

pub(in crate::tools::jwt::ui) fn id() -> Id {
    Id::unique("jwt_header")
}

impl JwtTool {
    pub(in crate::tools::jwt::ui) fn show_header(
        &mut self,
        ui: &mut Ui,
        area: Rect,
        texts: &Texts,
        actions: &mut Vec<Action>,
    ) {
        let mut clicks = Clicks::default();
        let limit = self.settings.text_limit();
        // Pendant un calcul, ou s'il a échoué, le résultat est celui de l'ancien texte.
        let is_current = !self.is_waiting() && self.interruption.is_none();
        let mut toggles = false;
        let mut formats = false;
        let can_copy = !self.header.is_blank();
        let is_locked = self.header.is_locked();
        let field = &mut self.header;
        let report = &self.report.header;
        let compact_size = report.compact_size.filter(|_| is_current);
        // RG-504 : la couleur de sa partie du token.
        let color = theme::tool_color(ui.visuals(), themes::HEADER);
        block::show(
            ui,
            area,
            RichText::new(&texts.header).color(color),
            |ui| {
                toggles = lock_button(ui, texts.fields(), &texts.header, is_locked, true);
                clicks.copy_and_paste(ui, texts.fields(), &texts.header, can_copy);
                // RG-114
                formats = icon_button::show(ui, icons::BRACKETS_CURLY, &texts.format, None, true);
            },
            |ui, title| {
                json_messages(ui, field, report, limit, texts);
                large_warning(ui, field, compact_size, texts.fields());
                let options = Options {
                    is_bare: true,
                    // RG-505
                    colors: Colors::Code("json"),
                    has_numbers: true,
                    ..Options::new(id(), title, &texts.header, texts.fields(), limit)
                };
                actions.extend(field.show(ui, &options).map(Action::Header));
            },
        );
        if formats {
            actions.push(Action::Format);
        }
        if toggles {
            self.header.toggle_lock();
        }
        if clicks.apply(ui, &mut self.header) {
            actions.push(Action::Copy(Copy::Header));
        }
    }
}
