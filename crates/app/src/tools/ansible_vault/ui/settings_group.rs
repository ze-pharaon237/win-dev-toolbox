//! Le groupe « Ansible Vault » de la page Réglages (F-49, ADR 0029).

use eframe::egui::Ui;

use crate::{
    tools::ansible_vault::{VaultTool, texts::Texts},
    ui::components::settings::{calculation_rows, setting_row::choices},
};

impl VaultTool {
    pub(in crate::tools::ansible_vault) fn show_settings_group(
        &mut self,
        ui: &mut Ui,
        texts: &Texts,
    ) {
        // RG-230
        let (common, current) = (texts.language.texts(), self.settings.on_close);
        let on_close = calculation_rows::on_close(ui, common, &texts.on_close_help, current);
        if let Some(on_close) = on_close {
            self.settings.on_close = on_close;
        }

        // RG-236. RG-239 : un échec est repris et signalé à la fermeture.
        let states = [(true, &*texts.common().yes), (false, &*texts.common().no)];
        let (name, help) = (&texts.keep_password, &texts.keep_password_help);
        if let Some(keeps) = choices(ui, name, help, self.settings.keep_password, states) {
            self.settings.keep_password = keeps;
            let _ = self.apply_password_settings();
        }
        if self.settings.keep_password {
            // RG-237
            let (name, help) = (&texts.encrypt_password, &texts.encrypt_password_help);
            let current = self.settings.encrypt_password;
            if let Some(encrypts) = choices(ui, name, help, current, states) {
                self.settings.encrypt_password = encrypts;
                let _ = self.apply_password_settings();
            }
        }

        let current = self.settings.update_delay_ms;
        if let Some(delay) = calculation_rows::update_delay(ui, common, current) {
            self.settings.update_delay_ms = delay;
        }

        let current = self.settings.max_text_kb;
        if let Some(size) = calculation_rows::max_text(ui, common, &texts.max_text_help, current) {
            self.settings.max_text_kb = size;
        }
    }
}
