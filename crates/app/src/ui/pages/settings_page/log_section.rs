//! La rubrique Journal (F-15).

use std::num::NonZeroU16;

use eframe::egui::{Button, Ui};

use super::Request;
use crate::{
    core::{
        i18n::Language,
        settings::{LogLevel, Settings},
    },
    system::folder::AppFolder,
    ui::components::{
        number_picker::NumberPicker,
        settings::{
            setting_card,
            setting_row::{choices, number, on_off, row},
        },
    },
};

/// RG-697 : en jours. `settings.toml` en accepte davantage.
const MOST_LOG_DAYS: u32 = 365;

pub fn show(
    ui: &mut Ui,
    settings: &mut Settings,
    language: Language,
    folder: &AppFolder,
) -> Option<Request> {
    let texts = &language.texts().settings;
    // RG-65, RG-66 : sans journal, le niveau n'a pas d'effet.
    let (name, help) = (&texts.log_enabled, &texts.log_enabled_help);
    if let Some(enabled) = on_off(ui, name, help, settings.log_enabled) {
        settings.log_enabled = enabled;
    }
    setting_card::show(ui, |ui| show_rows(ui, settings, language, folder))
}

fn show_rows(
    ui: &mut Ui,
    settings: &mut Settings,
    language: Language,
    folder: &AppFolder,
) -> Option<Request> {
    let texts = &language.texts().settings;
    ui.add_enabled_ui(settings.log_enabled, |ui| {
        let levels = [
            (LogLevel::Error, &*texts.level_error),
            (LogLevel::Warning, &*texts.level_warning),
            (LogLevel::Info, &*texts.level_info),
            (LogLevel::Debug, &*texts.level_debug),
        ];
        let (name, help) = (&texts.log_level, &texts.log_level_help);
        if let Some(level) = choices(ui, name, help, settings.log_level, levels) {
            settings.log_level = level;
        }
    });
    let common = &language.texts().common;
    let picker = NumberPicker {
        value: settings.log_days.get().into(),
        limits: 1..=MOST_LOG_DAYS,
        step: 1,
        units: [&texts.day, &texts.days],
        less: &common.less,
        more: &common.more,
    };
    let (name, help) = (&texts.log_days, &texts.log_days_help);
    let chosen = number(ui, name, help, picker);
    let chosen = chosen.and_then(|days| u16::try_from(days).ok());
    if let Some(days) = chosen.and_then(NonZeroU16::new) {
        settings.log_days = days;
    }
    let mut request = None;
    row(ui, &texts.log_folder, &texts.log_folder_help, |ui| {
        // RG-41 : sans dossier modifiable, il n'y a pas de journal.
        let enabled = folder.writable_root().is_some();
        let button = Button::new(&texts.open_folder);
        if ui.add_enabled(enabled, button).clicked() {
            request = Some(Request::OpenLogs);
        }
    });
    request
}
