//! La page de l'outil, de haut en bas. Elle ne fait que placer les éléments.

use eframe::egui::{Key, Popup, Ui};

use super::actions::Action;
use crate::{
    tools::trivy::{
        End, Refusal, TrivyTool,
        domain::{files::tag, scan::Failure},
        texts::Texts,
    },
    ui::components::messages::message,
};

impl TrivyTool {
    pub(in crate::tools::trivy) fn show(&mut self, ui: &mut Ui, texts: &Texts) -> Vec<Action> {
        let mut actions = Vec::new();
        if self.opened.is_none() {
            self.show_file_bar(ui, texts, &mut actions);
            if tag::parse(&self.tag).is_none() {
                message::error(ui, &texts.wrong_tag);
            }
        }
        self.show_problems(ui, texts);
        self.show_search(ui, texts, &mut actions);
        self.show_files_to_scan(ui, texts, &mut actions);
        if self.is_busy() {
            self.show_progress(ui, texts, &mut actions);
        }
        self.show_end(ui, texts);
        self.show_messages(ui, texts);
        // RG-270 : un résultat ouvert prend la place de la liste.
        if self.opened.is_some() {
            self.show_opened_result(ui, texts, &mut actions);
            // Une question ou un menu ouvert se ferme en premier.
            let is_free = self.question.is_none() && !Popup::is_any_open(ui.ctx());
            if is_free && ui.input(|input| input.key_pressed(Key::Escape)) {
                // RG-553 : la recherche d'abord.
                let opened = self.opened.as_mut();
                if !opened.is_some_and(|opened| opened.clear_search(ui)) {
                    actions.push(Action::CloseResult);
                }
            }
        } else {
            self.show_project_list(ui, texts, &mut actions);
            // RG-658
            let is_free = self.question.is_none() && !Popup::is_any_open(ui.ctx());
            let is_escape = ui.input(|input| input.key_pressed(Key::Escape));
            if is_free && is_escape && self.list_search.clear() {
                ui.ctx().request_repaint();
            }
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

    /// Ce qui empêche de choisir un fichier, ou de garder la liste.
    fn show_problems(&self, ui: &mut Ui, texts: &Texts) {
        if self.is_on_network {
            message::error(ui, &texts.folder_on_network);
        }
        if self.is_list_set_aside {
            message::warning(ui, &texts.list_set_aside);
        }
        if self.scans.as_ref().is_some_and(|scans| scans.is_failing()) {
            message::error(ui, &texts.list_not_saved);
        }
        match &self.refusal {
            None => {}
            Some(Refusal::NotAccepted) => {
                message::error(ui, &texts.with_files(&texts.not_accepted));
            }
            Some(Refusal::OwnFile) => message::error(ui, &texts.own_file),
            Some(Refusal::OneFile) => message::error(ui, &texts.one_file),
            Some(Refusal::Busy) => message::warning(ui, &texts.busy),
            Some(Refusal::BusyWithBase) => message::warning(ui, &texts.busy_base),
            Some(Refusal::FolderReadOnly) => message::error(ui, &texts.folder_read_only),
            Some(Refusal::NothingFound) => {
                message::warning(ui, &texts.with_files(&texts.nothing_found));
            }
            Some(Refusal::Unreachable(path)) => {
                let path = path.display().to_string();
                message::error(ui, &texts.unreachable.replace("{path}", &path));
            }
        }
    }

    /// RG-16 : ce qui n'a pas marché dans la dernière série. La raison est aussi sur chaque ligne.
    fn show_end(&self, ui: &mut Ui, texts: &Texts) {
        let end = match &self.end {
            None => return,
            Some(End::Cancelled) => return message::info(ui, &texts.cancelled),
            Some(End::Crashed) => return message::error(ui, &texts.crashed),
            Some(End::Base(_)) => return self.show_base_end(ui, texts),
            Some(End::Done(end)) => end,
        };
        for &old in &end.old_bases {
            message::warning(ui, &texts.old_base(old));
        }
        if end.failures.len() > 1 {
            message::error(ui, &texts.failures(end.failures.len()));
        }
        // RG-292 : celui qui arrête la série est toujours expliqué en entier.
        let explained = end.failures.iter().filter(|(_, failure)| {
            end.failures.len() == 1 || matches!(failure, Failure::NotEnoughSpace(_))
        });
        for &(id, failure) in explained {
            let list = self.scans.as_ref().map(|scans| scans.list());
            let entry = list.as_ref().and_then(|list| list.get(id));
            let Some(name) = entry.map(|entry| entry.file_name()) else {
                continue;
            };
            let preserved = self.settings.free_space();
            message::error(ui, &texts.failure(failure, &name, preserved));
        }
    }
}
