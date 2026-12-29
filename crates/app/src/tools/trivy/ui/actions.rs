//! Ce que je demande en cliquant ou en déposant un fichier, et ce que l'outil en fait.

use std::{path::PathBuf, sync::mpsc, thread};

use eframe::egui::Ui;

use super::questions::Question;
use crate::{
    system::folder,
    tools::trivy::{
        Followed, Refusal, StopReason, Stopped, TrivyTool,
        domain::{
            accepted_file::FileKind,
            bases::{self, Base},
            scan::Request,
            settings::MavenAccess,
        },
        texts::Texts,
    },
};

pub enum Action {
    PickFile,
    /// RG-240 : déposés dans la fenêtre.
    Drop(Vec<PathBuf>),
    Cancel,
    OpenLocation(Base),
    AskToClean(Base),
}

/// Un fichier accepté, en attente de mes réponses.
#[derive(Clone, Debug)]
pub struct Chosen {
    pub file: PathBuf,
    pub kind: FileKind,
}

impl TrivyTool {
    pub(in crate::tools::trivy) fn act(&mut self, ui: &Ui, texts: &Texts, action: Action) {
        match action {
            Action::PickFile => self.open_dialog(ui, texts),
            Action::Drop(files) => match <[PathBuf; 1]>::try_from(files) {
                Ok([file]) => self.choose(ui, file),
                Err(_) => self.refusal = Some(Refusal::OneFile),
            },
            Action::Cancel => self.cancel_scan(),
            Action::OpenLocation(base) => {
                let folders = self.folders.as_ref();
                let opened = folders.map(|folders| folder::open(&folders.base(base)));
                self.space.is_not_opened = !matches!(opened, Some(Ok(())));
            }
            Action::AskToClean(base) => self.question = Some(Question::Clean(base)),
        }
    }

    /// RG-07 : la fenêtre de Windows attend mon choix dans son propre thread.
    fn open_dialog(&mut self, ui: &Ui, texts: &Texts) {
        let (sender, receiver) = mpsc::channel();
        self.picking = Some(receiver);
        let pick_file = self.pick_file.clone();
        let filter = texts.file_filter.clone();
        let ctx = ui.ctx().clone();
        thread::spawn(move || {
            // Si l'appli s'est fermée entre-temps, personne n'attend plus la réponse.
            let _ = sender.send(pick_file(&filter));
            ctx.request_repaint();
        });
    }

    pub(in crate::tools::trivy) fn follow_choice(&mut self, ui: &Ui) {
        let Some(picking) = &self.picking else { return };
        match picking.try_recv() {
            Err(mpsc::TryRecvError::Empty) => {}
            Ok(Some(file)) => {
                self.picking = None;
                self.choose(ui, file);
            }
            Ok(None) | Err(mpsc::TryRecvError::Disconnected) => self.picking = None,
        }
    }

    /// RG-241 : accepte ou refuse, puis pose les questions utiles.
    fn choose(&mut self, ui: &Ui, file: PathBuf) {
        // RG-295 : la page dit déjà pourquoi, sans attendre un fichier.
        if self.is_on_network {
            return;
        }
        self.refusal = None;
        if self.is_scanning {
            self.refusal = Some(Refusal::Busy);
        } else if self.folders.is_none() {
            // RG-41
            self.refusal = Some(Refusal::FolderReadOnly);
        } else if let Some(kind) = FileKind::of(&file) {
            let chosen = Chosen { file, kind };
            match (kind, self.settings.maven_access) {
                // RG-285
                (FileKind::Pom, MavenAccess::Ask) => {
                    self.question = Some(Question::Maven {
                        chosen,
                        is_remembered: false,
                    });
                }
                (_, access) => self.prepare(ui, chosen, access == MavenAccess::Allow),
            }
        } else {
            self.refusal = Some(Refusal::NotAccepted);
        }
    }

    /// RG-253 : une base absente n'est jamais téléchargée sans mon accord.
    pub(super) fn prepare(&mut self, ui: &Ui, chosen: Chosen, uses_maven: bool) {
        let Some(folders) = &self.folders else { return };
        let needed = Base::needed_for(chosen.kind).iter().copied();
        let absent = needed.filter(|&base| bases::read(folders, base).is_none());
        let absent: Vec<Base> = absent.collect();
        if absent.is_empty() {
            self.scan(ui, chosen, uses_maven);
        } else {
            self.question = Some(Question::Download {
                chosen,
                uses_maven,
                bases: absent,
            });
        }
    }

    pub(super) fn scan(&mut self, ui: &Ui, chosen: Chosen, uses_maven: bool) {
        let followed = Followed {
            name: file_name(&chosen.file),
            progress: Default::default(),
        };
        // RG-290 : les réglages du moment.
        let request = Request {
            file: chosen.file,
            kind: chosen.kind,
            uses_maven,
            dev_dependencies: self.settings.includes_dev_dependencies(chosen.kind),
            base_updates: self.settings.base_updates,
            preserved_space: self.settings.free_space(),
            progress: followed.progress.clone(),
        };
        self.followed = Some(followed);
        self.stopped = None;
        self.is_scanning = true;
        let ctx = ui.ctx().clone();
        self.worker.submit(request, move || ctx.request_repaint());
    }

    /// RG-256
    pub(in crate::tools::trivy) fn cancel_scan(&mut self) {
        self.worker.cancel();
        if self.is_scanning {
            self.stop(StopReason::Cancelled);
        }
    }

    pub(super) fn stop(&mut self, reason: StopReason) {
        self.is_scanning = false;
        let name = self.followed.as_ref().map(|scan| scan.name.clone());
        self.stopped = Some(Stopped {
            name: name.unwrap_or_default(),
            reason,
        });
    }
}

fn file_name(file: &std::path::Path) -> String {
    let name = file.file_name().unwrap_or_default();
    name.to_string_lossy().into_owned()
}
