//! La ligne d'une base dans les réglages : sa date, « Mettre à jour » ou « Télécharger », et
//! l'avancement (RG-280, RG-316 à RG-318).

use std::sync::Arc;

use chrono::Utc;
use eframe::egui::{Align, Button, Layout, Ui};

use crate::{
    tools::trivy::{
        End, Followed, TrivyTool,
        domain::{
            bases::{Base, base_download::BaseDownload},
            scan::{Failure, job::Job},
        },
        texts::Texts,
        ui::{actions::Action, questions::Question, scan_follow::REFRESH},
    },
    ui::components::{messages::message, settings::setting_row::row},
};

/// Comment le dernier téléchargement d'une base s'est terminé.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BaseEnd {
    Done(Base),
    Failed(Base, Failure),
    Cancelled,
    Crashed,
}

impl TrivyTool {
    pub(super) fn show_base_row(
        &self,
        ui: &mut Ui,
        texts: &Texts,
        base: Base,
        actions: &mut Vec<Action>,
    ) {
        let (name, _) = texts.base(base);
        let status = self.base_status(ui, texts, base);
        row(ui, name, &status, |ui| {
            self.show_base_button(ui, texts, base, actions);
        });
    }

    /// RG-557 : la même chose dans le panneau de l'espace occupé, sous le nom de la base.
    pub(in crate::tools::trivy::ui) fn show_base_date(
        &self,
        ui: &mut Ui,
        texts: &Texts,
        base: Base,
        actions: &mut Vec<Action>,
    ) {
        ui.horizontal(|ui| {
            ui.weak(self.base_status(ui, texts, base));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                self.show_base_button(ui, texts, base, actions);
            });
        });
    }

    /// Sa date, ou l'avancement de son téléchargement.
    fn base_status(&self, ui: &Ui, texts: &Texts, base: Base) -> String {
        let is_running = self.downloading == Some(base);
        if is_running {
            ui.ctx().request_repaint_after(REFRESH);
            self.download_status(texts)
        } else {
            texts.base_status(self.space.base(base), Utc::now())
        }
    }

    fn show_base_button(&self, ui: &mut Ui, texts: &Texts, base: Base, actions: &mut Vec<Action>) {
        if self.downloading == Some(base) {
            if ui.button(&texts.common().cancel).clicked() {
                actions.push(Action::Cancel);
            }
            return;
        }
        let text = match self.space.base(base) {
            Some(_) => &texts.common().update,
            None => &texts.download,
        };
        // RG-41, RG-295 : sans dossier où l'installer, rien n'est téléchargé.
        let can_install = self.folders.is_some() && !self.is_on_network;
        let is_enabled = can_install && self.can_change_list();
        let button = ui.add_enabled(is_enabled, Button::new(text));
        if button.clicked() {
            actions.push(Action::DownloadBase(base));
        }
        let reason = if self.is_on_network {
            &texts.folder_on_network
        } else if self.folders.is_none() {
            &texts.folder_read_only
        } else if self.downloading.is_some() {
            &texts.busy_base
        } else {
            &texts.busy
        };
        button.on_disabled_hover_text(reason);
    }

    /// RG-250 : l'étape, le temps écoulé et les Mo.
    fn download_status(&self, texts: &Texts) -> String {
        let Some(followed) = &self.followed else {
            return String::new();
        };
        let now = followed.live.progress.snapshot();
        let (stage, elapsed) = (texts.stage(now.stage), Texts::elapsed(now.elapsed));
        let received = now.received.map(|received| texts.received_sizes(received));
        let received = received.map_or(String::new(), |sizes| format!(" · {sizes}"));
        format!("{stage} · {elapsed}{received}")
    }

    /// Le même message dans les réglages et dans l'outil. Rien après une série de scans.
    pub(in crate::tools::trivy::ui) fn show_base_end(&self, ui: &mut Ui, texts: &Texts) {
        let Some(End::Base(end)) = self.end else {
            return;
        };
        match end {
            BaseEnd::Done(base) => {
                let text = texts.base_updated.replace("{name}", texts.base(base).0);
                message::success(ui, &text);
            }
            BaseEnd::Failed(base, failure) => {
                let has_old = self.space.base(base).is_some();
                let preserved = self.settings.free_space();
                let text = texts.base_failure(base, failure, has_old, preserved);
                message::error(ui, &text);
            }
            BaseEnd::Cancelled => message::info(ui, &texts.base_cancelled),
            BaseEnd::Crashed => message::error(ui, &texts.base_crashed),
        }
    }

    /// RG-316, RG-317 : la question, sauf pour une base périmée.
    pub(in crate::tools::trivy::ui) fn ask_to_download_base(&mut self, ui: &Ui, base: Base) {
        // Pas depuis `space`, qui date de la dernière mesure.
        self.measure_space();
        let installed = self.space.base(base);
        if installed.is_some_and(|installed| installed.is_outdated(Utc::now())) {
            self.download_base(ui, base);
        } else {
            self.question = Some(Question::DownloadBase(base));
        }
    }

    pub(in crate::tools::trivy::ui) fn download_base(&mut self, ui: &Ui, base: Base) {
        if self.is_busy() {
            return;
        }
        let followed = Followed {
            ids: Vec::new(),
            live: Arc::default(),
        };
        let wanted = BaseDownload {
            base,
            preserved_space: self.settings.free_space(),
            progress: Arc::clone(&followed.live.progress),
        };
        self.followed = Some(followed);
        self.end = None;
        self.refusal = None;
        self.downloading = Some(base);
        let ctx = ui.ctx().clone();
        self.worker
            .submit(Job::Base(wanted), move || ctx.request_repaint());
    }
}
