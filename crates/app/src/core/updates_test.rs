use std::{collections::VecDeque, sync::mpsc::Sender};

use super::*;
use crate::test_bench::TestFolder;

pub fn version(text: &str) -> Version {
    text.parse().expect("valid version")
}

pub const DIGEST: Digest = Digest([7; 32]);

/// Répond ce que le test a prévu, dans l'ordre, et note ce qui lui est demandé. Sans réponse
/// prévue, il est « absent ».
#[derive(Default)]
pub struct FakeUpdater {
    replies: Mutex<VecDeque<Reply>>,
    calls: Mutex<Vec<String>>,
}

impl FakeUpdater {
    pub fn answering(replies: impl IntoIterator<Item = Reply>) -> Arc<Self> {
        Arc::new(Self {
            replies: Mutex::new(replies.into_iter().collect()),
            calls: Mutex::default(),
        })
    }

    pub fn calls(&self) -> Vec<String> {
        self.calls.lock().expect("no panic").clone()
    }

    fn note(&self, call: String) {
        self.calls.lock().expect("no panic").push(call);
    }
}

impl UpdateProgram for FakeUpdater {
    fn ask(&self, action: &str) -> Reply {
        self.note(action.to_owned());
        let reply = self.replies.lock().expect("no panic").pop_front();
        reply.unwrap_or(Reply::Failed(Failure::Unavailable))
    }

    fn install(&self, digest: Digest) -> bool {
        self.note(format!("install {digest}"));
        true
    }

    fn stop(&self) {
        self.note("stop".to_owned());
    }
}

/// Attend la réponse, qui vient d'un autre fil.
fn wait(updates: &mut Updates, done: &Receiver<()>) -> Option<Reply> {
    done.recv().expect("the answer wakes the window");
    updates.poll()
}

fn waker() -> (Sender<()>, Receiver<()>) {
    mpsc::channel()
}

// RG-749, RG-750 : installer demande une version annoncée, puis un clic.
#[test]
fn nothing_is_downloaded_before_a_version_is_announced() {
    let ready = Reply::Ready(version("0.7.0"), DIGEST);
    let program = FakeUpdater::answering([Reply::Available(version("0.7.0")), ready]);
    let mut updates = Updates::new(program.clone());
    updates.download(|| {});
    assert_eq!((updates.state(), updates.poll()), (State::Idle, None));

    let (sender, done) = waker();
    updates.check(Origin::Startup, move || {
        let _ = sender.send(());
    });
    assert_eq!(updates.state(), State::Checking);
    // Un second clic pendant la recherche ne fait rien.
    updates.check(Origin::Click, || {});
    let reply = wait(&mut updates, &done);
    assert_eq!(reply, Some(Reply::Available(version("0.7.0"))));
    assert_eq!(updates.state(), State::Available(version("0.7.0")));
    assert_eq!(updates.poll(), None);
    assert_eq!(program.calls(), [CHECK]);

    let (sender, done) = waker();
    updates.download_to_install(move || {
        let _ = sender.send(());
    });
    assert!(!updates.can_search_again());
    assert_eq!(wait(&mut updates, &done), Some(ready));
    assert!(updates.installs_next());
    assert_eq!(updates.origin(), Origin::Click);
    assert!(updates.install(DIGEST));
    drop(updates);
    let install = format!("install {DIGEST}");
    assert_eq!(program.calls(), [CHECK, DOWNLOAD, &install, "stop"]);
}

// RG-749 : même si le programme répond de travers, une recherche ne mène jamais à une installation.
#[test]
fn a_check_never_leads_to_an_installation() {
    let program = FakeUpdater::answering([Reply::Ready(version("0.7.0"), DIGEST)]);
    let mut updates = Updates::new(program);
    let (sender, done) = waker();
    updates.check(Origin::Click, move || {
        let _ = sender.send(());
    });
    let reply = wait(&mut updates, &done);
    assert_eq!(reply, Some(Reply::Failed(Failure::Invalid)));
    assert_eq!(updates.state(), State::Failed(Failure::Invalid));
}

// RG-749, RG-750 : téléchargée sans clic, une version attend, et n'est plus cherchée (RG-751).
#[test]
fn a_downloaded_version_waits() {
    let ready = Reply::Ready(version("0.7.0"), DIGEST);
    let program = FakeUpdater::answering([Reply::Available(version("0.7.0")), ready]);
    let mut updates = Updates::new(program.clone());
    assert!(updates.can_search_again());
    let (sender, done) = waker();
    updates.check(Origin::Interval, move || {
        let _ = sender.send(());
    });
    assert!(!updates.can_search_again());
    wait(&mut updates, &done);
    assert!(!updates.can_search_again());

    let (sender, done) = waker();
    updates.download(move || {
        let _ = sender.send(());
    });
    assert_eq!(wait(&mut updates, &done), Some(ready));
    assert_eq!(updates.state(), State::Ready(version("0.7.0"), DIGEST));
    assert!(!updates.installs_next() && !updates.can_search_again());
    assert_eq!(updates.origin(), Origin::Interval);
    assert_eq!(program.calls(), [CHECK, DOWNLOAD]);
}

// RG-749 : le nettoyage du démarrage effacerait un fichier téléchargé trop tôt.
#[test]
fn a_download_waits_for_the_cleaning() {
    let ready = Reply::Ready(version("0.7.0"), DIGEST);
    let program = FakeUpdater::answering([ready]);
    let mut updates = Updates::new(program.clone());
    updates.state = State::Available(version("0.7.0"));
    let (end, cleaning) = mpsc::channel::<()>();
    updates.cleaning = Some(thread::spawn(move || {
        let _ = cleaning.recv();
    }));
    let (sender, done) = waker();
    updates.download(move || {
        let _ = sender.send(());
    });
    thread::sleep(Duration::from_millis(50));
    assert!(program.calls().is_empty());
    drop(end);
    assert_eq!(wait(&mut updates, &done), Some(ready));
    assert_eq!(program.calls(), [DOWNLOAD]);
}

#[test]
fn a_missing_program_is_reported() {
    let test = TestFolder::new();
    let updater = Updater::new(&test.app_folder());
    assert_eq!(updater.ask(CHECK), Reply::Failed(Failure::Unavailable));
    assert!(!updater.install(DIGEST));
}

/// Un vrai programme, écrit en shell. C'est `sh` qui crée le fichier : Linux refuse de lancer un
/// fichier encore ouvert en écriture par ce programme de test.
#[cfg(unix)]
fn script(test: &TestFolder, body: &str) -> Updater {
    let status = Command::new("sh")
        .args([
            "-c",
            r#"printf '#!/bin/sh\n%s\n' "$1" > "$2" && chmod +x "$2""#,
            "sh",
        ])
        .arg(body)
        .arg(test.path().join(UPDATER_EXE))
        .status();
    assert!(status.is_ok_and(|status| status.success()));
    Updater::new(&test.app_folder())
}

#[cfg(unix)]
#[test]
fn only_an_expected_answer_is_accepted() {
    for (body, expected) in [
        ("echo available 0.7.0", Reply::Available(version("0.7.0"))),
        (r#"[ "$1" = check ] && echo up-to-date"#, Reply::UpToDate),
        ("echo hello", Reply::Failed(Failure::Unavailable)),
        ("exit 1", Reply::Failed(Failure::Unavailable)),
        ("yes up-to-date", Reply::Failed(Failure::Unavailable)),
    ] {
        let test = TestFolder::new();
        assert_eq!(script(&test, body).ask(CHECK), expected, "{body}");
    }
}

// RG-06 : fermer l'appli arrête la recherche, et plus rien n'est lancé ensuite.
#[cfg(unix)]
#[test]
fn stopping_ends_the_running_program() {
    let test = TestFolder::new();
    let updater = Arc::new(script(&test, "exec sleep 60"));
    let copy = Arc::clone(&updater);
    let asking = thread::spawn(move || copy.ask(CHECK));
    while updater.running.lock().expect("no panic").child.is_none() {
        thread::sleep(Duration::from_millis(5));
    }
    let start = std::time::Instant::now();
    updater.stop();
    let reply = asking.join().expect("no panic");
    assert_eq!(reply, Reply::Failed(Failure::Unavailable));
    assert!(start.elapsed() < Duration::from_secs(10));
    assert_eq!(updater.ask(CHECK), Reply::Failed(Failure::Unavailable));
    assert!(updater.running.lock().expect("no panic").child.is_none());
}

// ADR 0013, ADR 0016 : ce qui reste d'une mise à jour est supprimé, et rien d'autre.
#[test]
fn leftovers_are_cleaned() {
    let test = TestFolder::new();
    let cache = test.path().join(CACHE);
    let previous = cache.join(UPDATE_FOLDER).join("previous");
    fs::create_dir_all(&previous).expect("fake folder");
    fs::write(previous.join(UPDATER_EXE), "old").expect("fake file");
    fs::write(cache.join("other"), "kept").expect("fake file");
    // ADR 0016 : la 0.6.0 travaillait dans `cache/update/`, et y laisse son installeur.
    let old = test.path().join(OLD_CACHE).join(UPDATE_FOLDER);
    fs::create_dir_all(&old).expect("fake folder");
    fs::write(old.join("setup.exe"), "old").expect("fake file");
    clean(test.path());
    assert!(!test.path().join(OLD_CACHE).exists());
    assert!(!cache.join(UPDATE_FOLDER).exists());
    assert!(cache.join("other").exists());
    clean(test.path());
}
