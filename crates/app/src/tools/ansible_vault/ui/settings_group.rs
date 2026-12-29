//! Le groupe « Ansible Vault » de la page Réglages (F-49, ADR 0029).

use eframe::egui::Ui;

use crate::{
    tools::ansible_vault::{
        VaultTool,
        domain::settings::{DELAYS, OnClose, SIZES, size_in_bytes},
        texts::Texts,
    },
    ui::components::setting_row::{choices, list},
};

impl VaultTool {
    pub(in crate::tools::ansible_vault) fn show_settings_group(
        &mut self,
        ui: &mut Ui,
        texts: &Texts,
    ) {
        // RG-230
        let answers = [
            (OnClose::Ask, &*texts.ask),
            (OnClose::Keep, &*texts.keep),
            (OnClose::Discard, &*texts.discard),
        ];
        let (name, help) = (&texts.on_close, &texts.on_close_help);
        if let Some(on_close) = choices(ui, name, help, self.settings.on_close, answers) {
            self.settings.on_close = on_close;
        }

        // RG-236. RG-239 : un échec est repris et signalé à la fermeture.
        let states = [(true, &*texts.yes), (false, &*texts.no)];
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

        let delays = DELAYS.map(|delay| (delay, texts.delay(delay)));
        let delays = delays.iter().map(|(delay, text)| (*delay, text.as_str()));
        let (name, help) = (&texts.update_delay, &texts.update_delay_help);
        if let Some(delay) = choices(ui, name, help, self.settings.update_delay_ms, delays) {
            self.settings.update_delay_ms = delay;
        }

        // RG-234
        let label = |size| match size {
            0 => texts.no_limit.clone(),
            size => texts.fields().size(size_in_bytes(size)),
        };
        let sizes = SIZES.map(|size| (size, label(size)));
        let current = self.settings.max_text_kb;
        let (name, help) = (&texts.max_text, &texts.max_text_help);
        if let Some(size) = list(ui, name, help, (current, &label(current)), &sizes) {
            self.settings.max_text_kb = size;
        }
    }
}
