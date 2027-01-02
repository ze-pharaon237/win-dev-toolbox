//! Le travail en cours, et « Annuler ».

use std::time::Duration;

use eframe::egui::{Context, ProgressBar};

use crate::{
    core::{backup_file::Progress, i18n::Language},
    ui::components::dialogs::dialog,
};

const STEP: Duration = Duration::from_millis(100);

/// Rend vrai si « Annuler » est cliqué.
pub fn show(ctx: &Context, title: &str, progress: &Progress, language: Language) -> bool {
    ctx.request_repaint_after(STEP);
    let buttons = [((), &*language.texts().common.cancel)];
    let answer = dialog::show(ctx, title, buttons, (), |ui| {
        ui.add(ProgressBar::new(progress.part()));
    });
    answer.is_some()
}
