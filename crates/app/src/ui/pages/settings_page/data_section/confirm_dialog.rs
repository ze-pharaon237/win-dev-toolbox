//! La confirmation avant de tout remplacer (RG-774).

use eframe::egui::Context;

use super::background_work::Checked;
use crate::{
    core::i18n::Language,
    ui::components::{dialogs::dialog, messages::message},
};

const GAP: f32 = 8.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    Restore,
    BackUpFirst,
    Cancel,
}

pub fn show(ctx: &Context, checked: &Checked, language: Language) -> Option<Answer> {
    let (texts, common) = (&language.texts().data, &language.texts().common);
    let buttons = [
        (Answer::Restore, &*texts.restore_action),
        (Answer::BackUpFirst, &*texts.backup_first),
        (Answer::Cancel, &*common.cancel),
    ];
    dialog::show_removal(ctx, &texts.confirm_title, buttons, Answer::Cancel, |ui| {
        ui.label(texts.about(checked.about, checked.notes, common));
        ui.add_space(GAP);
        message::warning(ui, &texts.confirm_replaced);
        ui.label(&texts.confirm_restart);
    })
}
