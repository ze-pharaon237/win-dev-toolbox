//! Les mises à jour vues de l'appli (F-16, ADR 0013). RG-12 : c'est `updater.exe` qui utilise le
//! réseau. L'appli le lance dans un autre fil (RG-07) et attend sa réponse. Sans affichage.

use std::{
    fs,
    io::{self, Read as _},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        Arc, Mutex,
        mpsc::{self, Receiver, TryRecvError},
    },
    thread::{self, JoinHandle},
    time::Duration,
};

use update_protocol::{
    CHECK, DOWNLOAD, Digest, Failure, INSTALL, Reply, UPDATE_FOLDER, UPDATER_EXE, Version,
};

use crate::system::folder::{AppFolder, CACHE, OLD_CACHE};

#[cfg(test)]
#[path = "updates_test.rs"]
pub mod updates_test;

/// Plus long que n'importe quelle réponse. Au-delà, ce n'est pas `updater.exe` qui parle.
const MAX_REPLY: u64 = 200;

/// `updater.exe`, remplacé dans les tests.
pub trait UpdateProgram: Send + Sync {
    /// Lance « check » ou « download », et attend la réponse.
    fn ask(&self, action: &str) -> Reply;
    /// Lance l'installation, qui attend la fermeture de l'appli. Rend faux si rien n'est lancé.
    fn install(&self, digest: Digest) -> bool;
    /// Arrête une recherche ou un téléchargement : rien ne reste après la fermeture (RG-06).
    fn stop(&self);
}

/// Ce que montre la page Réglages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Idle,
    Checking,
    UpToDate,
    Available(Version),
    Downloading(Version),
    /// RG-750 : sur le disque, et son empreinte est la bonne. L'installation attend un clic.
    Ready(Version, Digest),
    Failed(Failure),
}

/// Ce qui a lancé la dernière recherche, ou le dernier téléchargement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    Click,
    Startup,
    /// RG-748 : l'appli est restée ouverte assez longtemps.
    Interval,
}

pub struct Updates {
    state: State,
    origin: Origin,
    /// RG-750 : le clic qui a lancé le téléchargement demandait aussi l'installation.
    installs_next: bool,
    /// Le nettoyage du démarrage, dans son fil.
    cleaning: Option<JoinHandle<()>>,
    answer: Option<Receiver<Reply>>,
    program: Arc<dyn UpdateProgram>,
}

impl Updates {
    pub fn new(program: Arc<dyn UpdateProgram>) -> Self {
        Self {
            state: State::Idle,
            origin: Origin::Click,
            installs_next: false,
            cleaning: None,
            answer: None,
            program,
        }
    }

    pub fn state(&self) -> State {
        self.state
    }

    /// Montre un état sans passer par une vraie réponse.
    #[cfg(test)]
    pub fn show_in_tests(&mut self, state: State) {
        self.state = state;
    }

    pub fn origin(&self) -> Origin {
        self.origin
    }

    pub fn installs_next(&self) -> bool {
        self.installs_next
    }

    /// RG-751 : rien n'est en cours, et aucune version n'est déjà trouvée.
    pub fn can_search_again(&self) -> bool {
        let is_found = matches!(self.state, State::Available(_) | State::Ready(..));
        self.answer.is_none() && !is_found
    }

    /// `wake` est appelée à l'arrivée de la réponse, pour redessiner la fenêtre.
    pub fn check(&mut self, origin: Origin, wake: impl FnOnce() + Send + 'static) {
        if self.answer.is_none() {
            self.state = State::Checking;
            self.origin = origin;
            self.ask(CHECK, wake);
        }
    }

    /// RG-749 : sans clic, pour une version que la recherche vient de trouver. Elle attendra ensuite.
    pub fn download(&mut self, wake: impl FnOnce() + Send + 'static) {
        self.start_download(false, wake);
    }

    /// RG-750 : après un clic. L'installation suit.
    pub fn download_to_install(&mut self, wake: impl FnOnce() + Send + 'static) {
        self.origin = Origin::Click;
        self.start_download(true, wake);
    }

    fn start_download(&mut self, installs_next: bool, wake: impl FnOnce() + Send + 'static) {
        if let State::Available(version) = self.state {
            self.state = State::Downloading(version);
            self.installs_next = installs_next;
            self.ask(DOWNLOAD, wake);
        }
    }

    /// ADR 0013 : efface ce qui reste d'une mise à jour, dans un autre fil.
    pub fn clean(&mut self, root: PathBuf) {
        self.cleaning = Some(thread::spawn(move || clean(&root)));
    }

    fn ask(&mut self, action: &'static str, wake: impl FnOnce() + Send + 'static) {
        let (sender, receiver) = mpsc::channel();
        self.answer = Some(receiver);
        let program = Arc::clone(&self.program);
        // Le nettoyage effacerait le fichier téléchargé : il passe d'abord.
        let cleaning = (action == DOWNLOAD).then(|| self.cleaning.take());
        thread::spawn(move || {
            if let Some(cleaning) = cleaning.flatten() {
                // Un nettoyage raté n'empêche pas de télécharger.
                let _ = cleaning.join();
            }
            // Si l'appli s'est fermée entre-temps, personne n'attend plus la réponse.
            let _ = sender.send(program.ask(action));
            wake();
        });
    }

    /// Rend la réponse une seule fois, quand elle est arrivée.
    pub fn poll(&mut self) -> Option<Reply> {
        let reply = match self.answer.as_ref()?.try_recv() {
            Ok(reply) => reply,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => Reply::Failed(Failure::Unavailable),
        };
        self.answer = None;
        let (state, reply) = match (self.state, reply) {
            (_, Reply::UpToDate) => (State::UpToDate, reply),
            (_, Reply::Failed(failure)) => (State::Failed(failure), reply),
            (State::Checking, Reply::Available(version)) => (State::Available(version), reply),
            (State::Downloading(_), Reply::Ready(version, digest)) => {
                (State::Ready(version, digest), reply)
            }
            // RG-749 : une recherche ne peut jamais mener à une installation.
            _ => {
                let failure = Failure::Invalid;
                (State::Failed(failure), Reply::Failed(failure))
            }
        };
        self.state = state;
        Some(reply)
    }

    /// Rend vrai si l'appli doit maintenant se fermer.
    pub fn install(&mut self, digest: Digest) -> bool {
        let started = self.program.install(digest);
        if !started {
            self.state = State::Failed(Failure::Unavailable);
        }
        started
    }
}

impl Drop for Updates {
    fn drop(&mut self) {
        self.program.stop();
    }
}

/// Le vrai `updater.exe`, à côté de l'appli.
pub struct Updater {
    path: Option<PathBuf>,
    running: Mutex<Running>,
}

#[derive(Default)]
struct Running {
    child: Option<Child>,
    /// L'appli se ferme : plus rien ne doit être lancé.
    stopped: bool,
}

impl Updater {
    pub fn new(folder: &AppFolder) -> Self {
        Self {
            path: folder.root().map(|root| root.join(UPDATER_EXE)),
            running: Mutex::default(),
        }
    }

    fn command(&self) -> Option<Command> {
        let mut command = Command::new(self.path.as_ref()?);
        command
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        Some(command)
    }

    /// `None` si le programme est absent, bloqué, arrêté, ou s'il répond autre chose que prévu.
    fn run(&self, action: &str) -> Option<Reply> {
        let mut command = self.command()?;
        command.arg(action).stdout(Stdio::piped());
        let output = {
            let mut running = self.running.lock().ok()?;
            if running.stopped {
                return None;
            }
            let mut child = command.spawn().ok()?;
            let output = child.stdout.take();
            running.child = Some(child);
            output?
        };
        // Le verrou est rendu : `stop` peut arrêter le programme pendant cette lecture.
        let mut text = String::new();
        let read = output.take(MAX_REPLY).read_to_string(&mut text);
        let child = self.running.lock().ok()?.child.take();
        if let Some(mut child) = child {
            child.wait().ok()?;
        }
        read.ok()?;
        text.parse().ok()
    }
}

impl UpdateProgram for Updater {
    fn ask(&self, action: &str) -> Reply {
        self.run(action)
            .unwrap_or(Reply::Failed(Failure::Unavailable))
    }

    fn install(&self, digest: Digest) -> bool {
        self.command().is_some_and(|mut command| {
            let command = command.arg(INSTALL).arg(digest.to_string());
            command.spawn().is_ok()
        })
    }

    fn stop(&self) {
        if let Ok(mut running) = self.running.lock() {
            running.stopped = true;
            if let Some(child) = &mut running.child {
                // Déjà terminé : il n'y a rien à arrêter.
                let _ = child.kill();
            }
        }
    }
}

/// Supprime ce qui reste d'une mise à jour. Juste après une installation, l'ancien `updater.exe`
/// finit de se fermer : il faut parfois plusieurs essais.
/// ADR 0016 : jusqu'à la 0.8.0, ce dossier était dans `cache/`, qui ne sert plus.
fn clean(root: &Path) {
    let folders = [root.join(CACHE).join(UPDATE_FOLDER), root.join(OLD_CACHE)];
    for _ in 0..5 {
        let is_left = |folder: &PathBuf| match fs::remove_dir_all(folder) {
            Ok(()) => false,
            Err(error) => error.kind() != io::ErrorKind::NotFound,
        };
        // Les deux sont essayés, même si le premier résiste.
        if folders.iter().filter(|folder| is_left(folder)).count() == 0 {
            return;
        }
        thread::sleep(Duration::from_secs(1));
    }
}
