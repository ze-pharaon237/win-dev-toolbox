//! Lance `trivy.exe` et le suit jusqu'à sa fin (RG-250, RG-256, RG-257).

use std::{
    collections::BTreeSet,
    env,
    io::Read as _,
    path::Path,
    process::{Command, Stdio},
    sync::mpsc::{self, RecvTimeoutError},
    thread,
    time::Duration,
};

use super::{
    command::{self, Step},
    progress::Progress,
    trivy_output::{Heard, TrivyOutput},
};
use crate::{
    core::worker::{Cancel, Cancelled},
    system::child_process,
    tools::trivy::domain::{bases::Folders, results::report},
};

/// Entre deux contrôles de « Annuler », quand Trivy ne dit rien.
const PATIENCE: Duration = Duration::from_millis(50);
/// Ce qu'écrit Trivy quand le disque est plein, sous Windows puis sous Linux.
const DISK_FULL: [&str; 2] = ["not enough space on the disk", "no space left on device"];

/// `trivy.exe` est absent, ou Windows refuse de le lancer.
#[derive(Debug)]
pub struct NotStarted;

/// Ce que Trivy a laissé derrière lui, en plus de son rapport.
#[derive(Debug, Default)]
pub struct Ended {
    pub is_success: bool,
    pub is_disk_full: bool,
    /// RG-283 : les bibliothèques dont il n'a pas trouvé la description.
    pub not_found: BTreeSet<String>,
}

pub fn run(
    program: &Path,
    step: Step<'_>,
    folders: &Folders,
    progress: &Progress,
    cancel: &Cancel,
) -> Result<Result<Ended, NotStarted>, Cancelled> {
    let mut command = Command::new(program);
    command
        .args(command::arguments(step, folders))
        .env_clear()
        .envs(command::environment(env::vars_os(), folders))
        // Un `trivy.yaml` déposé ailleurs ne peut pas être lu.
        .current_dir(&folders.scan)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    // En quittant cette fonction, même par « ? », `guarded` arrête Trivy.
    let Ok(mut guarded) = child_process::spawn(&mut command) else {
        return Ok(Err(NotStarted));
    };
    let Some(mut errors) = guarded.child.stderr.take() else {
        return Ok(Err(NotStarted));
    };
    // Une lecture ne peut pas être interrompue : elle a son propre thread, qui finit avec Trivy.
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let mut chunk = [0; 8192];
        while let Ok(size @ 1..) = errors.read(&mut chunk) {
            if sender.send(chunk[..size].to_vec()).is_err() {
                return;
            }
        }
    });

    let mut ended = Ended::default();
    let mut output = TrivyOutput::default();
    loop {
        cancel.check()?;
        match receiver.recv_timeout(PATIENCE) {
            Ok(chunk) => ended.follow(output.read(&chunk), progress),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    ended.follow(output.finish(), progress);
    // Il a fermé sa sortie : il ne lui reste qu'à se terminer.
    ended.is_success = loop {
        cancel.check()?;
        match guarded.child.try_wait() {
            Ok(Some(status)) => break status.success(),
            Ok(None) => thread::sleep(PATIENCE),
            Err(_) => break false,
        }
    };
    Ok(Ok(ended))
}

impl Ended {
    fn follow(&mut self, heard: Vec<Heard>, progress: &Progress) {
        for heard in heard {
            match heard {
                Heard::Received(received) => progress.receive(received),
                Heard::Message(message) => {
                    let lower = message.to_lowercase();
                    self.is_disk_full |= DISK_FULL.iter().any(|text| lower.contains(text));
                    if let Some(library) = report::missing_library(&message) {
                        self.not_found.insert(library.to_owned());
                    }
                    progress.add_message(message);
                }
            }
        }
    }
}
