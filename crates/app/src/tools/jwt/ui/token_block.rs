//! Le bloc « Token ».

use eframe::egui::{Id, Rect, Ui};
use egui_phosphor::regular as icons;

use super::{
    actions::{Action, Copy},
    block_buttons::{Clicks, lock_button},
    field_messages::{bottom_messages, large_warning, too_long_message},
    text_field::Options,
};
use crate::{
    tools::jwt::{
        Interruption, JwtTool,
        domain::analysis::{Part, Problem},
        texts::Texts,
    },
    ui::components::{block, icon_button, message},
};

/// RG-125 : RAM prise par le token s'il est modifiable, mesurée au cadrage. Il tient sur une ligne :
/// il en demande plus qu'un JSON.
const MEMORY_PER_BYTE: usize = 380;

pub(super) fn id() -> Id {
    Id::unique("jwt_token")
}

impl JwtTool {
    pub(super) fn show_token(
        &mut self,
        ui: &mut Ui,
        area: Rect,
        texts: &Texts,
        actions: &mut Vec<Action>,
    ) {
        let mut clicks = Clicks::default();
        let limit = self.settings.text_limit();
        let mut toggles = false;
        let mut copies_bearer = false;
        let mut wants_original = false;
        let can_copy = self.can_copy_token();
        let can_restore = self.can_restore_original();
        let is_locked = self.token.is_locked();
        block::show(
            ui,
            area,
            &texts.token,
            |ui| toggles = lock_button(ui, texts, &texts.token, is_locked, true),
            |ui| {
                clicks.copy_and_paste(ui, texts, &texts.token, can_copy);
                // RG-127
                let icon = icons::IDENTIFICATION_CARD;
                copies_bearer = icon_button::show(ui, icon, &texts.copy_bearer, None, can_copy);
                // RG-104, RG-168
                let icon = icons::ARROW_COUNTER_CLOCKWISE;
                wants_original = icon_button::show(ui, icon, &texts.original, None, can_restore);
            },
            |ui, title| {
                bottom_messages(ui, self.has_token_messages(), |ui| {
                    self.token_messages(ui, texts, actions);
                });
                large_warning(ui, &self.token, MEMORY_PER_BYTE, texts);
                let options = Options {
                    id: id(),
                    title,
                    title_text: &texts.token,
                    read_only: false,
                    texts,
                    limit,
                    has_numbers: false,
                    has_icons: false,
                    is_masked: false,
                    summary: None,
                    dates: &[],
                    describe_date: &|_| String::new(),
                    keeps_previous: true,
                };
                actions.extend(self.token.show(ui, &options).map(Action::Token));
            },
        );
        if toggles {
            self.token.toggle_lock();
        }
        if copies_bearer {
            actions.push(Action::Copy(Copy::Bearer));
        }
        if wants_original {
            actions.push(Action::Original);
        }
        clicks.apply(ui, &mut self.token, id(), Copy::Token, actions);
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
                Interruption::Cancelled => message::warning(ui, &texts.cancelled),
                Interruption::Crashed => message::error(ui, &texts.crashed),
            }
            if ui.button(&texts.update).clicked() {
                actions.push(Action::Update);
            }
        }
        too_long_message(ui, &self.token, self.settings.text_limit(), texts);
        if self.is_known()
            && let Some(problem) = self.report.problem
        {
            message::error(ui, &problem_text(problem, texts));
        }
        if self.is_out_of_date() {
            message::warning(ui, &texts.out_of_date);
        }
    }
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
