//! La page de l'outil, de haut en bas. Elle ne fait que placer les éléments.

use eframe::egui::Ui;

use super::actions::Action;
use crate::{
    tools::trivy::{Refusal, StopReason, TrivyTool, texts::Texts},
    ui::components::message,
};

impl TrivyTool {
    pub(in crate::tools::trivy) fn show(&mut self, ui: &mut Ui, texts: &Texts) -> Vec<Action> {
        let mut actions = Vec::new();
        self.show_file_bar(ui, texts, &mut actions);
        if self.is_on_network {
            message::error(ui, &texts.folder_on_network);
        }
        self.show_refusal(ui, texts);
        if self.is_scanning {
            self.show_progress(ui, texts, &mut actions);
        }
        self.show_stop_reason(ui, texts);
        self.show_messages(ui, texts);
        self.show_result(ui, texts);
        if self.followed.is_none() && !self.is_on_network {
            ui.weak(&texts.empty_page);
        }
        // RG-240 : n'importe où dans la fenêtre, sauf devant une question.
        if self.question.is_none() {
            let files = ui.input(|input| input.raw.dropped_files.clone());
            if !files.is_empty() {
                let files = files.iter().map(|file| file.path().to_owned());
                actions.push(Action::Drop(files.collect()));
            }
        }
        actions
    }

    fn show_refusal(&self, ui: &mut Ui, texts: &Texts) {
        match self.refusal {
            None => {}
            Some(Refusal::NotAccepted) => message::error(ui, &texts.not_accepted),
            Some(Refusal::OneFile) => message::error(ui, &texts.one_file),
            Some(Refusal::Busy) => message::warning(ui, &texts.busy),
            Some(Refusal::FolderReadOnly) => message::error(ui, &texts.folder_read_only),
        }
    }

    /// RG-16 : pourquoi le dernier scan n'a pas de résultat.
    fn show_stop_reason(&self, ui: &mut Ui, texts: &Texts) {
        let Some(stopped) = &self.stopped else { return };
        let name = &stopped.name;
        match stopped.reason {
            StopReason::Cancelled => message::info(ui, &texts.cancelled.replace("{name}", name)),
            StopReason::Crashed => message::error(ui, &texts.crashed.replace("{name}", name)),
            StopReason::Failed(failure) => {
                let preserved = self.settings.free_space();
                message::error(ui, &texts.failure(failure, name, preserved));
            }
        }
    }
}
