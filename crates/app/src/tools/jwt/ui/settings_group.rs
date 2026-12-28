//! Le groupe « JWT » de la page Réglages (F-35, ADR 0014).

use eframe::egui::Ui;

use super::confirmation::Confirmation;
use crate::{
    tools::jwt::{
        JwtTool,
        domain::settings::{DELAYS, OnClose, SIZES, size_in_bytes},
        texts::Texts,
    },
    ui::components::setting_row::{choices, list},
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
        let answers = [
            (OnClose::Ask, &*texts.ask),
            (OnClose::Keep, &*texts.keep),
            (OnClose::Discard, &*texts.discard),
        ];
        let (name, help) = (&texts.on_close, &texts.on_close_help);
        if let Some(on_close) = choices(ui, name, help, self.settings.on_close, answers) {
            self.settings.on_close = on_close;
            // RG-131. Pas encore ouverte, la session le fera en s'ouvrant.
            if on_close == OnClose::Keep && self.session.is_open() {
                self.session.keep_all(&mut self.worker);
            }
        }

        // RG-123
        let states = [(true, &*texts.yes), (false, &*texts.no)];
        let (name, help) = (&texts.keep_secrets, &texts.keep_secrets_help);
        let keeps_secrets = choices(ui, name, help, self.settings.keep_secrets, states);
        if let Some(keeps_secrets) = keeps_secrets.filter(|it| *it != self.settings.keep_secrets) {
            self.close_page(ui.ctx());
            self.settings.keep_secrets = keeps_secrets;
            let keeps_all = self.keeps_all();
            self.session.open_now(&mut self.worker, keeps_all);
            self.session.move_secrets(&mut self.worker, keeps_secrets);
        }

        // RG-129
        let delays = DELAYS.map(|delay| (delay, texts.delay(delay)));
        let delays = delays.iter().map(|(delay, text)| (*delay, text.as_str()));
        let (name, help) = (&texts.update_delay, &texts.update_delay_help);
        if let Some(delay) = choices(ui, name, help, self.settings.update_delay_ms, delays) {
            self.settings.update_delay_ms = delay;
        }

        // RG-100
        let label = |size| match size {
            0 => texts.no_limit.clone(),
            size => texts.size(size_in_bytes(size)),
        };
        let sizes = SIZES.map(|size| (size, label(size)));
        let current = self.settings.max_text_kb;
        let (name, help) = (&texts.max_text, &texts.max_text_help);
        if let Some(size) = list(ui, name, help, (current, &label(current)), &sizes) {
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
