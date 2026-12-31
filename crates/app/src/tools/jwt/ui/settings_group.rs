//! Le groupe « JWT » de la page Réglages (F-35, ADR 0014).

use eframe::egui::Ui;

use super::confirmation::Confirmation;
use crate::{
    core::calculation_settings::OnClose,
    tools::jwt::{JwtTool, texts::Texts},
    ui::components::settings::{calculation_rows, setting_row::choices},
};

impl JwtTool {
    pub(in crate::tools::jwt) fn show_settings_group(&mut self, ui: &mut Ui, texts: &Texts) {
        // RG-120
        let states = [(true, &*texts.enabled), (false, &*texts.disabled)];
        let (name, help) = (&texts.history, &texts.history_help);
        match choices(ui, name, help, self.settings.has_history, states) {
            Some(true) => self.settings.has_history = true,
            Some(false) if self.settings.has_history => self.ask_to_disable_history(ui),
            _ => {}
        }

        // RG-121
        let (common, current) = (texts.language.texts(), self.settings.on_close);
        let on_close = calculation_rows::on_close(ui, common, &texts.on_close_help, current);
        if let Some(on_close) = on_close {
            self.settings.on_close = on_close;
            // RG-131. Pas encore ouverte, la session le fera en s'ouvrant.
            if on_close == OnClose::Keep && self.session.is_open() {
                self.session.keep_all(&mut self.worker);
            }
        }

        // RG-123
        let states = [(true, &*texts.common().yes), (false, &*texts.common().no)];
        let (name, help) = (&texts.keep_secrets, &texts.keep_secrets_help);
        let keeps_secrets = choices(ui, name, help, self.settings.keep_secrets, states);
        if let Some(keeps_secrets) = keeps_secrets.filter(|it| *it != self.settings.keep_secrets) {
            self.close_page(ui.ctx());
            self.settings.keep_secrets = keeps_secrets;
            let keeps_all = self.keeps_all();
            self.session.open_now(&mut self.worker, keeps_all);
            self.session.move_secrets(&mut self.worker, keeps_secrets);
        }

        let current = self.settings.update_delay_ms;
        if let Some(delay) = calculation_rows::update_delay(ui, common, current) {
            self.settings.update_delay_ms = delay;
        }

        let current = self.settings.max_text_kb;
        if let Some(size) = calculation_rows::max_text(ui, common, &texts.max_text_help, current) {
            self.settings.max_text_kb = size;
        }
        self.show_confirmation(ui, texts);
    }

    /// RG-120 : une confirmation, s'il y a quelque chose à supprimer.
    fn ask_to_disable_history(&mut self, ui: &Ui) {
        self.close_page(ui.ctx());
        let keeps_all = self.keeps_all();
        self.session.open_now(&mut self.worker, keeps_all);
        let list = &self.session.list;
        let has_old_tokens = list.iter().any(|entry| entry.summary.has_old_tokens);
        if list.iter().len() > 1 || has_old_tokens {
            self.confirmation = Some(Confirmation::DisableHistory);
        } else {
            self.disable_history(ui.ctx());
        }
    }
}
