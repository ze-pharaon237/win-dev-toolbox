//! Les confirmations de l'outil : supprimer une page épinglée (RG-116), désactiver l'historique
//! (RG-120).

use eframe::egui::{Context, Ui};

use crate::{
    tools::jwt::{JwtTool, domain::pages::page_list::PageId, texts::Texts},
    ui::components::dialogs::dialog,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Confirmation {
    DeletePage(PageId),
    DisableHistory,
}

impl JwtTool {
    pub(in crate::tools::jwt) fn show_confirmation(&mut self, ui: &Ui, texts: &Texts) {
        let Some(confirmation) = self.confirmation else {
            return;
        };
        let (title, text, action) = match confirmation {
            Confirmation::DeletePage(_) => (
                &texts.delete_pinned_title,
                &texts.delete_pinned,
                &texts.common().delete,
            ),
            Confirmation::DisableHistory => (
                &texts.disable_history_title,
                &texts.disable_history,
                &texts.disable_and_delete,
            ),
        };
        let buttons = [
            (true, action.as_str()),
            (false, texts.common().cancel.as_str()),
        ];
        let answer = dialog::show(ui.ctx(), title, buttons, false, |ui| {
            ui.label(text);
        });
        let Some(is_confirmed) = answer else {
            return;
        };
        self.confirmation = None;
        if is_confirmed {
            self.confirm(ui.ctx(), confirmation);
        }
    }

    fn confirm(&mut self, ctx: &Context, confirmation: Confirmation) {
        match confirmation {
            Confirmation::DeletePage(id) => self.delete_page(ctx, id),
            Confirmation::DisableHistory => self.disable_history(ctx),
        }
    }

    /// RG-120 : il ne reste que la page affichée, sans épingle ni anciens tokens.
    pub(super) fn disable_history(&mut self, ctx: &Context) {
        self.close_page(ctx);
        self.settings.has_history = false;
        self.session.keep_only_current(&mut self.worker);
    }
}
