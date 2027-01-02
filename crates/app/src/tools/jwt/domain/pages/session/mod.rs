//! Les pages de l'outil, en mémoire et sur le disque (F-33, F-34). RG-132 : seule la page affichée est
//! en mémoire, et c'est l'outil qui la tient. Ici, on la lui donne et on la reprend.
//! RG-142 : le disque est lu et écrit par le thread des calculs. Sans egui (RG-19).

use std::{
    collections::HashMap,
    mem,
    path::Path,
    sync::{
        Arc,
        mpsc::{self, Receiver, Sender},
    },
    time::{Duration, Instant},
};

use super::{
    page::Page,
    page_files::{Opening, PageFiles, ReadError},
    page_list::{PageId, PageList},
};
use crate::{
    core::worker::Worker,
    tools::jwt::domain::{
        analysis::{Report, Request},
        signing::secret::Secret,
    },
};

#[cfg(test)]
#[path = "session_test.rs"]
mod session_test;

pub type Calculator = Worker<Request, Report>;
type Wake = Arc<dyn Fn() + Send + Sync>;

/// Ce que le thread répond, une fois le disque lu ou écrit.
enum Reply {
    Opened(Opening),
    Loaded(PageId, Box<Page>),
    /// La page n'est plus là, ou n'est pas lisible.
    Lost(PageId, ReadError),
    Saved(PageId),
    /// RG-135 : la page revient en mémoire.
    NotSaved(PageId, Box<Page>),
    /// Une page qui n'est pas affichée n'a pas pu être modifiée ou supprimée.
    Failed,
    /// RG-123 : retirée du disque, une clé reste en mémoire.
    Secret(PageId, Secret),
    Arranged {
        kept: Vec<PageId>,
        deleted: Vec<PageId>,
        is_complete: bool,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Closed,
    Opening,
    Open,
}

/// Ce que l'outil doit m'annoncer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct News {
    /// RG-134
    pub is_restored: bool,
    /// RG-124
    pub set_aside: usize,
    /// RG-135
    pub is_failing: bool,
}

pub struct Session {
    /// RG-41 : `None` si le dossier n'est pas modifiable. Tout reste alors en mémoire.
    files: Option<PageFiles>,
    state: State,
    pub list: PageList,
    /// Les pages qui ne sont pas sur le disque : nouvelles, ou pas encore enregistrées.
    held: HashMap<PageId, Page>,
    /// RG-123 : les clés, quand elles ne sont pas enregistrées. Jusqu'à la fermeture.
    secrets: HashMap<PageId, Secret>,
    /// La page demandée au disque, puis la page arrivée.
    awaited: Option<PageId>,
    loaded: Option<(PageId, Page)>,
    pub news: News,
    is_arranged: bool,
    sender: Sender<Reply>,
    receiver: Receiver<Reply>,
    /// Redessine la fenêtre à l'arrivée d'une réponse.
    wake: Wake,
}

/// Une page rendue à l'outil.
pub struct Loaded {
    pub page: Page,
    /// Elle n'est pas encore sur le disque.
    pub is_unsaved: bool,
}

impl Session {
    pub fn new(root: Option<&Path>) -> Self {
        let (sender, receiver) = mpsc::channel();
        Self {
            files: root.map(PageFiles::new),
            state: State::Closed,
            list: PageList::default(),
            held: HashMap::new(),
            secrets: HashMap::new(),
            awaited: None,
            loaded: None,
            news: News::default(),
            is_arranged: false,
            sender,
            receiver,
            wake: Arc::new(|| {}),
        }
    }

    pub fn has_files(&self) -> bool {
        self.files.is_some()
    }

    pub fn is_open(&self) -> bool {
        self.state == State::Open
    }

    pub fn wake_with(&mut self, wake: impl Fn() + Send + Sync + 'static) {
        self.wake = Arc::new(wake);
    }

    /// Demande un travail au thread. Rien ne se passe sans dossier modifiable.
    fn run(
        &self,
        worker: &mut Calculator,
        task: impl FnOnce(&PageFiles, &dyn Fn(Reply)) + Send + 'static,
    ) {
        let Some(files) = self.files.clone() else {
            return;
        };
        let sender = self.sender.clone();
        let wake = Arc::clone(&self.wake);
        worker.queue(move || {
            task(&files, &|reply| {
                // L'outil a disparu : personne n'attend plus la réponse.
                let _ = sender.send(reply);
                wake();
            });
        });
    }

    /// Lit la liste des pages. `keeps_all` : RG-131, avec « Conserver », tout va dans `session/`.
    pub fn open(&mut self, worker: &mut Calculator, keeps_all: bool) {
        if self.state != State::Closed {
            return;
        }
        if self.files.is_none() {
            self.state = State::Open;
            return;
        }
        self.state = State::Opening;
        self.run(worker, move |files, reply| {
            let mut opening = files.open();
            if keeps_all {
                keep_all(files, &mut opening.list);
            }
            // Sans index, la liste est refaite la prochaine fois (RG-136).
            let _ = files.write_index(&opening.list);
            reply(Reply::Opened(opening));
        });
    }

    /// Ouvre la liste et attend le disque. Hors de la page de l'outil : réglages et fermeture.
    pub fn open_now(&mut self, worker: &mut Calculator, keeps_all: bool) {
        self.open(worker, keeps_all);
        worker.finish();
        self.poll();
    }

    /// Traite les réponses arrivées.
    pub fn poll(&mut self) {
        while let Ok(reply) = self.receiver.try_recv() {
            self.follow(reply);
        }
    }

    /// Attend un peu la page affichée : elle arrive presque toujours avant, et rien ne clignote.
    pub fn wait_for_page(&mut self, patience: Duration) {
        let end = Instant::now() + patience;
        while self.state == State::Opening || self.awaited.is_some() {
            let left = end.saturating_duration_since(Instant::now());
            match self.receiver.recv_timeout(left) {
                Ok(reply) => self.follow(reply),
                Err(_) => return,
            }
        }
    }

    fn follow(&mut self, reply: Reply) {
        match reply {
            Reply::Opened(opening) => {
                self.state = State::Open;
                self.list = opening.list;
                self.news.is_restored = opening.is_restored;
                self.news.set_aside += opening.set_aside;
            }
            Reply::Loaded(id, page) => {
                if self.awaited == Some(id) {
                    self.awaited = None;
                    self.loaded = Some((id, *page));
                }
            }
            Reply::Lost(id, error) => {
                if self.awaited == Some(id) {
                    self.awaited = None;
                }
                // Son enregistrement vient d'échouer : elle est encore en mémoire.
                if !self.held.contains_key(&id) {
                    self.list.remove(id);
                }
                self.news.set_aside += usize::from(error == ReadError::Unreadable);
            }
            Reply::Saved(id) => {
                self.held.remove(&id);
                // Un essai réussi efface le message, sauf si une autre page attend encore.
                self.news.is_failing &= !self.held.is_empty();
            }
            Reply::NotSaved(id, page) => {
                self.news.is_failing = true;
                // Supprimée entre-temps, elle ne revient pas.
                if self.list.get(id).is_some() {
                    self.held.insert(id, *page);
                }
            }
            Reply::Failed => self.news.is_failing = true,
            Reply::Secret(id, secret) => {
                self.secrets.insert(id, secret);
            }
            Reply::Arranged {
                kept,
                deleted,
                is_complete,
            } => {
                for id in kept {
                    if let Some(entry) = self.list.get_mut(id) {
                        entry.is_kept = true;
                    }
                }
                for id in deleted {
                    self.forget(id);
                }
                self.is_arranged = is_complete;
            }
        }
    }

    fn forget(&mut self, id: PageId) {
        self.list.remove(id);
        self.held.remove(&id);
        self.secrets.remove(&id);
        if self.awaited == Some(id) {
            self.awaited = None;
        }
    }

    /// Une nouvelle page, pas encore sur le disque.
    pub fn add(&mut self, page: Page, after: Option<PageId>) -> PageId {
        let id = self.list.add(&page, after);
        self.held.insert(id, page);
        id
    }

    /// RG-132 : demande la page affichée. Elle est rendue par `take_page`.
    pub fn request_page(&mut self, worker: &mut Calculator) {
        let id = self.list.current;
        if self.awaited == Some(id) || self.held.contains_key(&id) {
            return;
        }
        if self.list.get(id).is_none() {
            return;
        }
        self.awaited = Some(id);
        self.loaded = None;
        // La page affichée est retrouvée même après un arrêt brutal (RG-122).
        let list = self.list.clone();
        self.run(worker, move |files, reply| {
            reply(match files.read(id) {
                Ok(page) => Reply::Loaded(id, Box::new(page)),
                Err(error) => Reply::Lost(id, error),
            });
            let _ = files.write_index(&list);
        });
    }

    pub fn take_page(&mut self) -> Option<Loaded> {
        let id = self.list.current;
        let held = self.held.remove(&id);
        let is_unsaved = held.is_some();
        let loaded = self.loaded.take().filter(|(loaded, _)| *loaded == id);
        let mut page = held.or(loaded.map(|(_, page)| page))?;
        if let Some(secret) = self.secrets.get(&id) {
            page.secret = Some(secret.clone());
        }
        // Le nom et l'épingle ont pu changer pendant la lecture.
        if let Some(entry) = self.list.get(id) {
            page.name.clone_from(&entry.name);
            page.is_pinned = entry.is_pinned;
        }
        self.awaited = None;
        Some(Loaded { page, is_unsaved })
    }

    /// RG-133 : enregistre une page. RG-123 : sans sa clé, si elle ne doit pas être écrite.
    pub fn save(
        &mut self,
        worker: &mut Calculator,
        id: PageId,
        mut page: Page,
        keeps_secrets: bool,
        keeps_all: bool,
    ) {
        if keeps_secrets {
            self.secrets.remove(&id);
        } else if let Some(secret) = page.secret.take() {
            self.secrets.insert(id, secret);
        }
        let Some(entry) = self.list.get_mut(id) else {
            return;
        };
        page.name.clone_from(&entry.name);
        page.is_pinned = entry.is_pinned;
        entry.summary.clone_from(&page.summary);
        self.held.remove(&id);
        if self.files.is_none() {
            self.held.insert(id, page);
            return;
        }
        entry.is_kept |= keeps_all || entry.is_pinned;
        let is_kept = entry.is_kept;
        let list = self.list.clone();
        self.run(worker, move |files, reply| {
            let written = files.write(id, is_kept, &page);
            reply(match written.and_then(|()| files.write_index(&list)) {
                Ok(()) => Reply::Saved(id),
                Err(_) => Reply::NotSaved(id, Box::new(page)),
            });
        });
    }

    /// RG-135 : des pages que le disque a refusées.
    pub fn holds_pages(&self) -> bool {
        !self.held.is_empty()
    }

    /// RG-135 : réessaie d'enregistrer les pages qui sont encore en mémoire.
    pub fn save_held(&mut self, worker: &mut Calculator, keeps_secrets: bool, keeps_all: bool) {
        if self.files.is_none() {
            return;
        }
        for (id, mut page) in mem::take(&mut self.held) {
            // Sa clé a pu y être remise par une réponse du disque.
            if page.secret.is_none() {
                page.secret = self.secrets.get(&id).cloned();
            }
            self.save(worker, id, page, keeps_secrets, keeps_all);
        }
    }

    /// Modifie une page qui n'est pas affichée : nom, épingle, clé ou anciens tokens.
    fn edit(
        &mut self,
        worker: &mut Calculator,
        id: PageId,
        change: impl FnOnce(&mut Page) -> Option<Reply> + Send + 'static,
    ) {
        if let Some(page) = self.held.get_mut(&id) {
            if let Some(reply) = change(page) {
                self.follow(reply);
            }
            return;
        }
        let Some(entry) = self.list.get_mut(id) else {
            return;
        };
        entry.is_kept |= entry.is_pinned;
        let is_kept = entry.is_kept;
        let list = self.list.clone();
        self.run(worker, move |files, reply| {
            let mut page = match files.read(id) {
                Ok(page) => page,
                Err(error) => return reply(Reply::Lost(id, error)),
            };
            let answer = change(&mut page);
            let written = files.write(id, is_kept, &page);
            reply(match written.and_then(|()| files.write_index(&list)) {
                Ok(()) => Reply::Saved(id),
                Err(_) => Reply::NotSaved(id, Box::new(page)),
            });
            if let Some(answer) = answer {
                reply(answer);
            }
        });
    }

    /// RG-116
    pub fn rename(&mut self, worker: &mut Calculator, id: PageId, name: String) {
        if let Some(entry) = self.list.get_mut(id) {
            entry.name.clone_from(&name);
        }
        self.edit(worker, id, move |page| {
            page.name = name;
            None
        });
    }

    /// RG-131 : épingler déplace tout de suite la page dans `session/`.
    pub fn pin(&mut self, worker: &mut Calculator, id: PageId, is_pinned: bool) {
        self.list.set_pinned(id, is_pinned);
        self.edit(worker, id, move |page| {
            page.is_pinned = is_pinned;
            None
        });
    }

    /// RG-116 : la copie est indépendante, et pas épinglée. Elle devient la page affichée.
    pub fn duplicate(
        &mut self,
        worker: &mut Calculator,
        id: PageId,
        name: String,
        keeps_all: bool,
    ) {
        let copy = if let Some(original) = self.held.get(&id) {
            let mut page = original.clone();
            page.name = name;
            page.is_pinned = false;
            self.add(page, Some(id))
        } else {
            let mut page = Page::new(name.clone());
            if let Some(entry) = self.list.get(id) {
                page.summary.clone_from(&entry.summary);
            }
            let copy = self.list.add(&page, Some(id));
            if let Some(entry) = self.list.get_mut(copy) {
                entry.is_kept = keeps_all;
            }
            let list = self.list.clone();
            self.run(worker, move |files, reply| {
                let mut page = match files.read(id) {
                    Ok(page) => page,
                    Err(error) => {
                        reply(Reply::Lost(copy, ReadError::Missing));
                        return reply(Reply::Lost(id, error));
                    }
                };
                page.name = name;
                page.is_pinned = false;
                let written = files.write(copy, keeps_all, &page);
                reply(match written.and_then(|()| files.write_index(&list)) {
                    Ok(()) => Reply::Saved(copy),
                    Err(_) => Reply::NotSaved(copy, Box::new(page)),
                });
            });
            copy
        };
        if let Some(secret) = self.secrets.get(&id).cloned() {
            self.secrets.insert(copy, secret);
        }
        self.list.current = copy;
    }

    /// Supprime une page et son fichier.
    pub fn remove(&mut self, worker: &mut Calculator, id: PageId) {
        self.forget(id);
        let list = self.list.clone();
        self.run(worker, move |files, reply| {
            let deleted = files.delete(id);
            if deleted.and_then(|()| files.write_index(&list)).is_err() {
                reply(Reply::Failed);
            }
        });
    }

    /// RG-120 : ne garde que la page affichée, sans épingle ni anciens tokens.
    pub fn keep_only_current(&mut self, worker: &mut Calculator) {
        let current = self.list.current;
        for id in self.list.ids() {
            if id != current {
                self.remove(worker, id);
            }
        }
        self.list.set_pinned(current, false);
        if let Some(entry) = self.list.get_mut(current) {
            entry.summary.has_old_tokens = false;
        }
        self.edit(worker, current, |page| {
            page.is_pinned = false;
            page.old_tokens.clear();
            page.summary.has_old_tokens = false;
            None
        });
    }

    /// RG-123 : retire tout de suite les clés du disque, ou les y remet.
    pub fn move_secrets(&mut self, worker: &mut Calculator, keeps_secrets: bool) {
        for id in self.list.ids() {
            if keeps_secrets {
                if let Some(secret) = self.secrets.remove(&id) {
                    self.edit(worker, id, move |page| {
                        page.secret = Some(secret);
                        None
                    });
                }
            } else {
                self.edit(worker, id, move |page| {
                    page.secret.take().map(|secret| Reply::Secret(id, secret))
                });
            }
        }
    }

    /// RG-131 : le réglage vient de passer à « Conserver ».
    pub fn keep_all(&mut self, worker: &mut Calculator) {
        let mut list = self.list.clone();
        self.run(worker, move |files, reply| {
            let is_complete = keep_all(files, &mut list);
            let kept = list.iter().filter(|entry| entry.is_kept);
            reply(Reply::Arranged {
                kept: kept.map(|entry| entry.id).collect(),
                deleted: Vec::new(),
                is_complete,
            });
            if !is_complete {
                reply(Reply::Failed);
            }
        });
    }

    /// RG-140 : cette page a une clé qui n'est pas sur le disque.
    pub fn has_unsaved_secret(&self, id: PageId) -> bool {
        self.secrets
            .get(&id)
            .is_some_and(|secret| !secret.is_blank())
    }

    /// RG-134 : garde les pages épinglées, et les autres si `keeps_others`. Supprime le reste, seulement
    /// une fois les premières en sûreté. RG-161 : rend faux si une page à garder ne peut pas l'être.
    pub fn close(
        &mut self,
        worker: &mut Calculator,
        keeps_secrets: bool,
        keeps_others: bool,
    ) -> bool {
        if self.files.is_none() {
            return true;
        }
        let is_kept = |id: &PageId| {
            let entry = self.list.get(*id);
            keeps_others || entry.is_some_and(|entry| entry.is_pinned)
        };
        let (kept, discarded): (Vec<_>, Vec<_>) = self.list.ids().into_iter().partition(is_kept);
        // Une page à supprimer n'a pas besoin d'être enregistrée.
        self.held.retain(|id, _| kept.contains(id));
        self.save_held(worker, keeps_secrets, true);
        worker.finish();
        self.poll();
        if !self.held.is_empty() {
            return false;
        }

        let mut index = self.list.clone();
        index.retain(|entry| kept.contains(&entry.id));
        index.is_closed = true;
        self.is_arranged = false;
        self.run(worker, move |files, reply| {
            let count = kept.len();
            let kept: Vec<_> = kept
                .into_iter()
                .filter(|id| files.keep(*id).is_ok())
                .collect();
            let mut deleted = Vec::new();
            let is_complete = kept.len() == count;
            if is_complete {
                for id in discarded {
                    match files.delete(id) {
                        Ok(()) => deleted.push(id),
                        // RG-161 : signalé, mais l'appli se ferme. Elle reviendra à l'ouverture.
                        Err(_) => reply(Reply::Failed),
                    }
                }
                // Sans index, il est refait à l'ouverture suivante (RG-136).
                let _ = files.write_index(&index);
            }
            reply(Reply::Arranged {
                kept,
                deleted,
                is_complete,
            });
        });
        worker.finish();
        self.poll();
        if self.is_arranged {
            let files = self.files.take();
            let wake = Arc::clone(&self.wake);
            let is_failing = self.news.is_failing;
            *self = Self::new(None);
            (self.files, self.wake) = (files, wake);
            self.news.is_failing = is_failing;
            return true;
        }
        self.news.is_failing = true;
        false
    }
}

/// Rend faux si une page n'a pas pu être déplacée. Elle est alors toujours dans `.cache/`.
fn keep_all(files: &PageFiles, list: &mut PageList) -> bool {
    let mut is_complete = true;
    for id in list.ids() {
        let is_kept = files.keep(id).is_ok();
        is_complete &= is_kept;
        if let Some(entry) = list.get_mut(id) {
            entry.is_kept |= is_kept;
        }
    }
    is_complete
}
