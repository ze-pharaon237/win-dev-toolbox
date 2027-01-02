//! Le bloc « Token » : sa ligne de titre, avec les états et les anciens tokens, puis le token (RG-715).

use eframe::egui::{Id, Rect, Ui};
use egui_phosphor::regular as icons;

use super::{field_messages::too_long_message, token_colors};
use crate::{
    tools::jwt::{
        Interruption, JwtTool,
        domain::analysis::{Part, Problem},
        texts::Texts,
        ui::{
            actions::{Action, Copy},
            pages::{old_tokens_list, pages_panel::PageAction},
        },
    },
    ui::components::{
        block,
        buttons::{
            block_buttons::{Clicks, lock_button},
            icon_button::{self, Look},
            panel_button,
        },
        messages::{
            field_messages::{bottom_messages, large_warning},
            message,
        },
        text_field::{Colors, Options, line_height, text_height},
        top_bar,
    },
};

mod token_states;

/// RG-502
const MOST_ROWS: usize = 3;

pub(in crate::tools::jwt::ui) fn id() -> Id {
    Id::unique("jwt_token")
}

impl JwtTool {
    pub(in crate::tools::jwt::ui) fn show_token(
        &mut self,
        ui: &mut Ui,
        area: Rect,
        texts: &Texts,
        now: i64,
        actions: &mut Vec<Action>,
        page_actions: &mut Vec<PageAction>,
    ) {
        let mut clicks = Clicks::default();
        let limit = self.settings.text_limit();
        let mut toggles = false;
        let mut copies_bearer = false;
        let mut wants_original = false;
        let can_copy = self.can_copy_token();
        let can_restore = self.can_restore_original();
        let is_locked = self.token.is_locked();
        let is_enlarged = self.is_token_enlarged;
        let mut resizes = false;
        let has_text = self.summary().has_text;
        let mut clears = false;
        let mut old_token = None;
        block::frame(ui, area, &texts.token, |ui| {
            // RG-715, RG-716
            let left = |ui: &mut Ui| {
                let title = self.token_title(ui, texts, page_actions);
                self.show_states(ui, texts, now);
                title
            };
            let title = block::title_line(ui, left, |ui| {
                // RG-120 : sans historique, il n'y a pas d'anciens tokens.
                if self.settings.has_history {
                    old_token = old_tokens_list::show(ui, texts, &self.old_tokens, now);
                }
                // RG-104, RG-168
                let icon = icons::ARROW_COUNTER_CLOCKWISE;
                wants_original = icon_button::show(ui, icon, &texts.original, None, can_restore);
                // RG-127
                let icon = icons::IDENTIFICATION_CARD;
                copies_bearer = icon_button::show(ui, icon, &texts.copy_bearer, None, can_copy);
                clicks.copy_and_paste(ui, texts.fields(), &texts.token, can_copy);
                toggles = lock_button(ui, texts.fields(), &texts.token, is_locked, true);
                // RG-544
                let (icon, text) = if is_enlarged {
                    (icons::ARROWS_IN, &texts.common().reduce)
                } else {
                    (icons::ARROWS_OUT, &texts.common().enlarge)
                };
                resizes = icon_button::show(ui, icon, text, None, true);
                top_bar::separator(ui);
                let (icon, look) = (icons::ERASER, Look::Removal);
                clears = icon_button::styled(ui, icon, &texts.clear, None, has_text, look);
            });
            // RG-502 : la carte a la hauteur de son titre, de son texte et de ses messages.
            let title_height = area.height() - ui.available_height();
            let mut text_height = text_height(ui, self.token.text(), MOST_ROWS);
            let messages = bottom_messages(ui, self.has_token_messages(), |ui| {
                self.token_messages(ui, texts, actions);
            }) + large_warning(ui, &self.token, None, texts.fields());
            if messages > 0.0 {
                // Ce que les messages laissent toujours au champ (RG-138).
                text_height = text_height.max(line_height(ui));
            }
            let height = (title_height + text_height + messages).ceil();
            if !is_enlarged && self.token_height.replace(height) != Some(height) {
                ui.ctx().request_repaint();
            }
            let options = Options {
                colors: Colors::Pieces(&token_colors::pieces),
                keeps_previous: true,
                cuts_anywhere: true,
                is_bare: true,
                // RG-738 : le numéro montre que le token se modifie, comme le contenu et l'en-tête.
                has_numbers: true,
                ..Options::new(id(), title, &texts.token, texts.fields(), limit)
            };
            actions.extend(self.token.show(ui, &options).map(Action::Token));
        });
        actions.extend(old_token);
        if clears {
            actions.push(Action::Clear);
        }
        if resizes {
            self.is_token_enlarged = !is_enlarged;
        }
        if toggles {
            self.token.toggle_lock();
        }
        if copies_bearer {
            actions.push(Action::Copy(Copy::Bearer));
        }
        if wants_original {
            actions.push(Action::Original);
        }
        if clicks.apply(ui, &mut self.token) {
            actions.push(Action::Copy(Copy::Token));
        }
    }

    /// Le bouton du panneau, puis « Token ».
    fn token_title(&self, ui: &mut Ui, texts: &Texts, page_actions: &mut Vec<PageAction>) -> Id {
        // RG-120 : sans historique, pas de panneau.
        if self.settings.has_history {
            let is_open = self.settings.is_panel_open;
            let text = if is_open {
                &texts.hide_pages
            } else {
                &texts.show_pages
            };
            if panel_button::show(ui, is_open, text) {
                page_actions.push(PageAction::TogglePanel);
            }
        }
        block::title(ui, &texts.token)
    }

    /// RG-717 : pendant l'ouverture d'une page.
    pub(in crate::tools::jwt::ui) fn show_opening(
        &self,
        ui: &mut Ui,
        area: Rect,
        texts: &Texts,
        page_actions: &mut Vec<PageAction>,
    ) {
        block::frame(ui, area, &texts.token, |ui| {
            ui.horizontal(|ui| {
                self.token_title(ui, texts, page_actions);
                ui.weak(&texts.common().opening);
            });
        });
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
                ui.label(&texts.common().computing);
                if ui.button(&texts.common().cancel).clicked() {
                    actions.push(Action::Cancel);
                }
            });
        }
        if let Some(interruption) = self.interruption {
            match interruption {
                Interruption::Cancelled => message::warning(ui, &texts.cancelled),
                Interruption::Crashed => message::error(ui, &texts.common().crashed),
            }
            if ui.button(&texts.common().update).clicked() {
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
