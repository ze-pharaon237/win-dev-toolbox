//! Ce que je demande dans l'outil, et ce qu'il en fait. Le choix des fichiers est dans
//! `files_to_scan.rs`.

use std::{
    path::{Path, PathBuf},
    sync::{Arc, mpsc},
    thread,
};

use eframe::egui::{Context, Ui};

use super::{
    questions::{Question, Removal},
    settings_group::base_row::BaseEnd,
};
use crate::{
    system::folder,
    tools::trivy::{
        End, Followed, Refusal, TrivyTool,
        domain::{
            bases::{self, Base},
            files::accepted_file::FileKind,
            scan::{
                job::Job,
                series::{Item, Series},
            },
            scan_list::{Entry, EntryId, Fold, Problem},
            settings::MavenAccess,
        },
        texts::Texts,
    },
    ui::components::messages::brief_message::BriefMessage,
};

pub enum Action {
    PickFile,
    PickFolder,
    /// RG-240 : déposés dans la fenêtre.
    Drop(Vec<PathBuf>),
    CancelSearch,
    /// RG-246
    ScanChoice,
    CloseChoice,
    Cancel,
    /// RG-280
    DownloadBase(Base),
    /// RG-293
    OpenLocation(Location),
    /// RG-650 : le vrai dossier de ce fichier.
    OpenFolder(EntryId),
    /// RG-268, RG-287 : avec confirmation.
    Ask(Question),
    /// Sans confirmation : une seule ligne, ou une seule copie (RG-294).
    Remove(Removal),
    /// RG-266
    Rescan(Vec<EntryId>),
    Update(Vec<EntryId>),
    /// RG-270
    OpenResult(EntryId),
    CloseResult,
    /// RG-273
    CopyLink(String),
    /// Replie ou déplie un projet ou un groupe.
    Toggle(Fold),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Location {
    Base(Base),
    Copies,
    Results,
}

/// Un fichier à scanner, en attente de mes réponses.
#[derive(Clone, Debug)]
pub struct Planned {
    pub file: PathBuf,
    pub kind: FileKind,
    pub tag: String,
    /// RG-266 : scanner la copie gardée, et non l'original.
    pub is_kept: bool,
}

impl Planned {
    fn again(entry: &Entry, is_kept: bool) -> Self {
        Self {
            file: entry.file.clone(),
            kind: entry.kind,
            tag: entry.tag.clone(),
            is_kept,
        }
    }
}

impl TrivyTool {
    pub(in crate::tools::trivy) fn act(&mut self, ui: &Ui, texts: &Texts, action: Action) {
        match action {
            Action::PickFile | Action::PickFolder => {
                self.open_dialog(ui, texts, matches!(action, Action::PickFolder));
            }
            Action::Drop(files) => match <[PathBuf; 1]>::try_from(files) {
                Ok([file]) => self.look_at(ui, file),
                Err(_) => self.refusal = Some(Refusal::OneFile),
            },
            Action::CancelSearch => {
                self.searcher.cancel();
                self.searching = None;
            }
            Action::ScanChoice => self.scan_choice(ui),
            Action::CloseChoice => self.choice = None,
            Action::Cancel => self.cancel_job(ui.ctx()),
            Action::DownloadBase(base) => self.ask_to_download_base(ui, base),
            Action::OpenLocation(location) => self.open_location(location),
            Action::OpenFolder(id) => self.open_original_folder(ui, id),
            Action::Ask(question) => self.question = Some(question),
            Action::Remove(removal) => self.remove(ui, &removal),
            Action::Rescan(ids) => self.scan_again(ui, &ids, true),
            Action::Update(ids) => self.scan_again(ui, &ids, false),
            Action::OpenResult(id) => self.open_result(ui, id),
            Action::CloseResult => self.opened = None,
            Action::CopyLink(link) => {
                ui.copy_text(link);
                self.brief = Some(BriefMessage::new(ui.ctx(), &texts.link_copied));
            }
            Action::Toggle(fold) => {
                // RG-660 : rien n'est retenu après la recherche.
                if self.list_search.toggle(&fold) {
                    return;
                }
                let Some(scans) = &self.scans else { return };
                scans.list().toggle(fold);
                self.save_soon();
            }
        }
    }

    /// Hors du fil de l'interface, et sans attendre la fin d'un scan (RG-07).
    pub(super) fn save_soon(&self) {
        if let Some(scans) = self.scans.clone() {
            // Un échec est retenu par `scans`, et affiché.
            thread::spawn(move || drop(scans.save()));
        }
    }

    fn open_location(&mut self, location: Location) {
        let folder = match location {
            Location::Base(base) => self.folders.as_ref().map(|folders| folders.base(base)),
            Location::Copies => self.scans.as_ref().map(|scans| scans.copies_folder()),
            Location::Results => self.scans.as_ref().map(|scans| scans.results_folder()),
        };
        let opened = folder.map(|folder| folder::open(&folder));
        self.space.is_not_opened = !matches!(opened, Some(Ok(())));
    }

    /// RG-652 : hors du fil de l'interface, car WSL peut mettre du temps à répondre (RG-07).
    fn open_original_folder(&mut self, ui: &Ui, id: EntryId) {
        let Some(scans) = &self.scans else { return };
        let list = scans.list();
        let folder = list.get(id).and_then(Entry::original_folder);
        let Some(folder) = folder.map(Path::to_owned) else {
            return;
        };
        drop(list);
        self.refusal = None;
        let (sender, receiver) = mpsc::channel();
        self.opening_folder = Some(receiver);
        let ctx = ui.ctx().clone();
        thread::spawn(move || {
            let missing = folder::open_existing(&folder).is_err().then_some(folder);
            // Si l'appli s'est fermée entre-temps, personne n'attend plus la réponse.
            let _ = sender.send(missing);
            ctx.request_repaint();
        });
    }

    pub(in crate::tools::trivy) fn follow_folder(&mut self, ui: &Ui, texts: &Texts) {
        let Some(opening) = &self.opening_folder else {
            return;
        };
        match opening.try_recv() {
            Err(mpsc::TryRecvError::Empty) => return,
            Ok(Some(folder)) => {
                // Le chemin est en haut de la page, qui a pu défiler : ce message-ci se voit toujours.
                self.brief = Some(BriefMessage::error(ui.ctx(), &texts.folder_missing));
                self.refusal = Some(Refusal::Unreachable(folder));
            }
            Ok(None) | Err(mpsc::TryRecvError::Disconnected) => {}
        }
        self.opening_folder = None;
    }

    fn scan_again(&mut self, ui: &Ui, ids: &[EntryId], is_kept: bool) {
        let Some(scans) = &self.scans else { return };
        let list = scans.list();
        let entries = ids.iter().filter_map(|&id| list.get(id));
        let planned = entries
            // RG-287 : sans copie, il n'y a rien à rescanner.
            .filter(|entry| !is_kept || entry.copy.is_some())
            .map(|entry| Planned::again(entry, is_kept))
            .collect();
        drop(list);
        self.plan(ui, planned);
    }

    /// Pose les questions utiles, une seule fois pour toute la série.
    pub(super) fn plan(&mut self, ui: &Ui, files: Vec<Planned>) {
        if files.is_empty() || self.is_busy() {
            return;
        }
        let has_pom = files.iter().any(|file| file.kind == FileKind::Pom);
        match self.settings.maven_access {
            // RG-285
            MavenAccess::Ask if has_pom => {
                self.question = Some(Question::Maven {
                    files,
                    is_remembered: false,
                });
            }
            access => self.prepare(ui, files, access == MavenAccess::Allow),
        }
    }

    /// RG-253 : une base absente n'est jamais téléchargée sans mon accord.
    pub(super) fn prepare(&mut self, ui: &Ui, files: Vec<Planned>, uses_maven: bool) {
        let Some(folders) = &self.folders else { return };
        let is_needed = |base: &Base| {
            let mut kinds = files.iter().map(|file| file.kind);
            kinds.any(|kind| Base::needed_for(kind).contains(base))
        };
        let absent = Base::ALL.into_iter().filter(is_needed);
        let absent = absent.filter(|&base| bases::read(folders, base).is_none());
        let absent: Vec<Base> = absent.collect();
        if absent.is_empty() {
            self.scan(ui, files, uses_maven);
        } else {
            self.question = Some(Question::Download {
                files,
                uses_maven,
                bases: absent,
            });
        }
    }

    pub(super) fn scan(&mut self, ui: &Ui, files: Vec<Planned>, uses_maven: bool) {
        let Some(scans) = self.scans.clone() else {
            return;
        };
        let mut items = Vec::new();
        {
            let mut list = scans.list();
            for file in files {
                let id = list.find_or_add(&file.file, file.kind, &file.tag);
                let Some(entry) = list.get_mut(id) else {
                    continue;
                };
                entry.problem = None;
                let kept_copy = file.is_kept.then(|| scans.copy_of(entry)).flatten();
                items.push(Item {
                    id,
                    kind: file.kind,
                    kept_copy,
                });
            }
        }
        let followed = Followed {
            ids: items.iter().map(|item| item.id).collect(),
            live: Arc::default(),
        };
        let series = Series {
            items,
            uses_maven,
            settings: self.settings.clone(),
            scans,
            live: Arc::clone(&followed.live),
        };
        self.followed = Some(followed);
        self.end = None;
        self.refusal = None;
        self.is_scanning = true;
        let ctx = ui.ctx().clone();
        self.worker
            .submit(Job::Series(series), move || ctx.request_repaint());
    }

    /// RG-256, RG-318
    pub(in crate::tools::trivy) fn cancel_job(&mut self, ctx: &Context) {
        // Avant d'arrêter la série : elle enregistre la liste en s'arrêtant.
        if self.is_scanning {
            self.stop(End::Cancelled, Problem::Cancelled);
        }
        self.worker.cancel();
        if self.downloading.take().is_some() {
            self.end = Some(End::Base(BaseEnd::Cancelled));
            // RG-316 : ses dates sont remises quand Trivy est arrêté. Elles sont relues après.
            self.clean_with(ctx, || Ok(()));
        }
    }

    /// Les fichiers restants. Seule une ligne sans résultat change d'état.
    pub(super) fn stop(&mut self, end: End, problem: Problem) {
        self.is_scanning = false;
        self.end = Some(end);
        let (Some(followed), Some(scans)) = (&self.followed, &self.scans) else {
            return;
        };
        let mut list = scans.list();
        for &id in followed.ids.iter().skip(followed.live.current()) {
            if let Some(entry) = list.get_mut(id).filter(|entry| entry.result.is_none()) {
                entry.problem = Some(problem);
            }
        }
    }
}
