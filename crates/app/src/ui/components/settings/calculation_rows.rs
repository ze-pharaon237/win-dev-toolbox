//! Les lignes de réglage communes à JWT et Ansible Vault : la fermeture, le délai et la taille maximale.
//! Chacune rend le choix cliqué.

use eframe::egui::Ui;

use super::setting_row::{choices, list};
use crate::core::{
    calculation_settings::{DELAYS, OnClose, SIZES, size_in_bytes},
    i18n::Texts,
};

/// RG-121, RG-230
pub fn on_close(ui: &mut Ui, texts: &Texts, help: &str, current: OnClose) -> Option<OnClose> {
    let texts = &texts.common;
    let answers = [
        (OnClose::Ask, &*texts.ask),
        (OnClose::Keep, &*texts.keep),
        (OnClose::Discard, &*texts.do_not_keep),
    ];
    choices(ui, &texts.on_close, help, current, answers)
}

/// RG-129, RG-176
pub fn update_delay(ui: &mut Ui, texts: &Texts, current: u32) -> Option<u32> {
    let texts = &texts.common;
    let delays = DELAYS.map(|delay| (delay, texts.delay(delay)));
    let delays = delays.iter().map(|(delay, text)| (*delay, text.as_str()));
    let (name, help) = (&texts.update_delay, &texts.update_delay_help);
    choices(ui, name, help, current, delays)
}

/// RG-100, RG-234
pub fn max_text(ui: &mut Ui, texts: &Texts, help: &str, current: u32) -> Option<u32> {
    let label = |size| match size {
        0 => texts.common.no_limit.clone(),
        size => texts.fields.size(size_in_bytes(size)),
    };
    let sizes = SIZES.map(|size| (size, label(size)));
    let name = &texts.common.max_text;
    list(ui, name, help, (current, &label(current)), &sizes)
}
