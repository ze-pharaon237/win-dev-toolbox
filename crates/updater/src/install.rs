//! Lance le nouvel installeur, et remet l'ancienne version en place s'il échoue (RG-52, ADR 0013).

use std::{
    fs::{self, OpenOptions},
    io,
    path::Path,
    process::{Command, ExitCode},
    thread,
    time::{Duration, Instant},
};

use update_protocol::{APP_EXE, Digest, UPDATE_FAILED, UPDATER_EXE};

use crate::{
    download::{SETUP, digest_of},
    update_folder,
};

#[cfg(test)]
#[path = "install_test.rs"]
mod install_test;

/// La copie de la version en place, dans le dossier de travail.
const PREVIOUS: &str = "previous";
/// Remplacés par l'installeur, en plus de `updater.exe`. Le deuxième n'existe pas dans le `.zip`, et les
/// deux derniers n'existent pas avant la 0.14.0.
const REPLACED: [&str; 5] = [
    APP_EXE,
    "uninstall.exe",
    "LICENSE.txt",
    "trivy.exe",
    "LICENSE-trivy.txt",
];
/// Le temps laissé à l'appli pour se fermer, et à l'antivirus pour rendre un fichier.
const PATIENCE: Duration = Duration::from_secs(30);

#[derive(Debug, PartialEq, Eq)]
struct Failed;

/// L'appli se ferme juste après avoir lancé cette action. Elle est rouverte dans tous les cas.
pub fn install_and_reopen(root: &Path, digest: Digest) -> ExitCode {
    let result = install(root, digest, PATIENCE, run_setup);
    let mut app = Command::new(root.join(APP_EXE));
    if result.is_err() {
        app.arg(UPDATE_FAILED);
    }
    match app.spawn() {
        Ok(_) if result.is_ok() => ExitCode::SUCCESS,
        _ => ExitCode::FAILURE,
    }
}

/// `run_setup` rend vrai si l'installeur a réussi. Remplacé dans les tests.
fn install(
    root: &Path,
    digest: Digest,
    patience: Duration,
    run_setup: impl FnOnce(&Path, &Path) -> bool,
) -> Result<(), Failed> {
    let folder = update_folder(root);
    let setup = folder.join(SETUP);
    let previous = folder.join(PREVIOUS);

    // Windows refuse d'ouvrir en écriture un exe qui tourne : c'est ainsi qu'on voit l'appli fermée.
    let app = root.join(APP_EXE);
    retry(patience, || OpenOptions::new().append(true).open(&app)).map_err(|_| Failed)?;
    // RG-51 : contrôlée une seconde fois, juste avant de lancer le fichier.
    if digest_of(&setup).ok() != Some(digest) {
        return Err(Failed);
    }
    back_up(root, &previous).map_err(|_| Failed)?;

    let installed = run_setup(&setup, root)
        && [APP_EXE, UPDATER_EXE]
            .iter()
            .all(|name| root.join(name).is_file());
    if !installed {
        restore(root, &previous, patience);
        return Err(Failed);
    }
    Ok(())
}

/// Rien n'est modifié si une copie échoue.
fn back_up(root: &Path, previous: &Path) -> io::Result<()> {
    fs::create_dir_all(previous)?;
    for name in REPLACED {
        let file = root.join(name);
        if file.exists() {
            fs::copy(file, previous.join(name))?;
        }
    }
    // Ce programme tourne : Windows interdit de l'écraser, mais permet de le déplacer.
    fs::rename(root.join(UPDATER_EXE), previous.join(UPDATER_EXE))
}

/// RG-52. Chaque fichier est remis, même si un autre résiste.
fn restore(root: &Path, previous: &Path, patience: Duration) {
    for name in REPLACED {
        let saved = previous.join(name);
        if saved.exists() {
            let _ = retry(patience, || fs::copy(&saved, root.join(name)));
        }
    }
    let _ = retry(patience, || {
        fs::rename(previous.join(UPDATER_EXE), root.join(UPDATER_EXE))
    });
}

/// Recommence jusqu'à ce que `action` réussisse ou que le temps soit écoulé.
fn retry<T>(patience: Duration, mut action: impl FnMut() -> io::Result<T>) -> io::Result<T> {
    let start = Instant::now();
    loop {
        match action() {
            Err(_) if start.elapsed() < patience => thread::sleep(Duration::from_millis(200)),
            result => return result,
        }
    }
}

/// `/S` : sans fenêtre. `/UPDATE` : ni raccourci, ni entrée de désinstallation pour un `.zip`.
fn run_setup(setup: &Path, root: &Path) -> bool {
    // RG-13 : l'installeur utilise le dossier temporaire indiqué par ces deux variables.
    let temporary = update_folder(root).join("tmp");
    if fs::create_dir_all(&temporary).is_err() {
        return false;
    }
    let mut command = Command::new(setup);
    command
        .args(["/S", "/UPDATE"])
        .env("TMP", &temporary)
        .env("TEMP", &temporary);
    add_folder(&mut command, root);
    command.status().is_ok_and(|status| status.success())
}

/// NSIS veut `/D=` en dernier et sans guillemets, même si le chemin contient des espaces.
#[cfg(windows)]
fn add_folder(command: &mut Command, root: &Path) {
    use std::{ffi::OsString, os::windows::process::CommandExt as _};

    let mut folder = OsString::from("/D=");
    folder.push(root);
    command.raw_arg(folder);
}

/// Linux ne sert qu'aux tests : l'installeur n'y est jamais lancé.
#[cfg(not(windows))]
fn add_folder(_command: &mut Command, _root: &Path) {}
