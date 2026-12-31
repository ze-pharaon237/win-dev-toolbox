//! Le bloc « Contenu ».

use eframe::egui::{Id, Rect, RichText, Ui};
use egui_phosphor::regular as icons;

use super::field_messages::json_messages;
use crate::{
    tools::jwt::{
        JwtTool,
        domain::{analysis::ContentKind, token::dates::DateValue},
        texts::Texts,
        themes,
        ui::{
            actions::{Action, Copy},
            dates::{date_bubble::bubbles, dates_menu},
        },
    },
    ui::{
        components::{
            block,
            buttons::{
                block_buttons::{Clicks, lock_button},
                icon_button,
            },
            messages::{field_messages::large_warning, message},
            text_field::{Access, Colors, Options},
        },
        theme,
    },
};

pub(in crate::tools::jwt::ui) fn id() -> Id {
    Id::unique("jwt_content")
}

impl JwtTool {
    pub(in crate::tools::jwt::ui) fn show_content(
        &mut self,
        ui: &mut Ui,
        area: Rect,
        texts: &Texts,
        now: i64,
        actions: &mut Vec<Action>,
    ) {
        let mut clicks = Clicks::default();
        let limit = self.settings.text_limit();
        // Pendant un calcul, ou s'il a échoué, le résultat est celui de l'ancien texte.
        let is_current = !self.is_waiting() && self.interruption.is_none();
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
        let compact_size = report.compact_size.filter(|_| is_current);
        // RG-504 : la couleur de sa partie du token.
        let color = theme::tool_color(ui.visuals(), themes::CONTENT);
        block::show(
            ui,
            area,
            RichText::new(&texts.content).color(color),
            |ui| {
                toggles = lock_button(ui, texts.fields(), &texts.content, is_locked, is_json);
                clicks.copy_and_paste(ui, texts.fields(), &texts.content, can_copy);
                formats = icon_button::show(ui, icons::BRACKETS_CURLY, &texts.format, None, true);
                lifetime = dates_menu::show(ui, texts, can_date);
            },
            |ui, title| {
                json_messages(ui, field, report, limit, texts);
                match kind {
                    ContentKind::Json => {
                        large_warning(ui, field, compact_size, texts.fields());
                    }
                    ContentKind::Text => message::info(ui, &texts.not_json),
                    ContentKind::Binary(size) => {
                        let text = texts.binary.replace("{size}", &texts.size(size));
                        message::info(ui, &text);
                    }
                    ContentKind::Encrypted => message::info(ui, &texts.encrypted),
                }
                let describe = |value: DateValue| texts.date_value(value, now);
                let options = Options {
                    access: if is_json {
                        Access::Editable
                    } else {
                        Access::Replaceable
                    },
                    is_bare: true,
                    // RG-505
                    colors: if is_json {
                        Colors::Code("json")
                    } else {
                        Colors::None
                    },
                    has_numbers: true,
                    has_icons: true,
                    bubbles: &|text| bubbles(text, &report.dates, &describe),
                    ..Options::new(id(), title, &texts.content, texts.fields(), limit)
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
        if clicks.apply(ui, &mut self.content) {
            actions.push(Action::Copy(Copy::Content));
        }
    }
}
