//! `updater.exe` : le seul programme du projet qui utilise le réseau (RG-12, RG-45, ADR 0013).
//! L'appli le lance avec une action et lit sa réponse, une ligne décrite dans `update-protocol`.

// Pas de console noire pendant une recherche, sauf en débogage.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{
    env,
    io::{self, Write as _},
    path::{Path, PathBuf},
    process::ExitCode,
};

use update_protocol::{CACHE, CHECK, DOWNLOAD, Digest, INSTALL, Reply, UPDATE_FOLDER, Version};

use crate::{github::Release, http::Transport};

mod download;
mod github;
// Sous Linux, seuls les tests utilisent tout ce fichier.
#[cfg_attr(not(windows), allow(dead_code))]
mod http;
mod install;
#[cfg(windows)]
mod winhttp;

#[cfg(test)]
mod main_test;
#[cfg(test)]
mod test_tools;

#[cfg(windows)]
use winhttp::WinHttp as Network;

/// Linux ne sert qu'aux tests : pas de réseau.
#[cfg(not(windows))]
struct Network;

#[cfg(not(windows))]
impl Transport for Network {
    fn get(
        &self,
        _: &http::Url,
        _: &mut http::Sink<'_>,
    ) -> Result<http::Answer, update_protocol::Failure> {
        Err(update_protocol::Failure::Network)
    }
}

/// Le dossier de travail. RG-13 : dans celui de l'appli.
fn update_folder(root: &Path) -> PathBuf {
    root.join(CACHE).join(UPDATE_FOLDER)
}

/// RG-50 : la recherche n'écrit rien. Seul « download » télécharge, et il n'installe rien.
fn search(network: &dyn Transport, current: Version, download_to: Option<&Path>) -> Reply {
    let result = github::newer_release(network, current).and_then(|release| {
        let Some(release) = release else {
            return Ok(Reply::UpToDate);
        };
        let Release {
            version, digest, ..
        } = release;
        let Some(folder) = download_to else {
            return Ok(Reply::Available(version));
        };
        download::download(network, &release, folder)?;
        Ok(Reply::Ready(version, digest))
    });
    result.unwrap_or_else(Reply::Failed)
}

fn main() -> ExitCode {
    let exe = env::current_exe().ok();
    let Some(root) = exe.as_deref().and_then(Path::parent) else {
        return ExitCode::FAILURE;
    };
    let Ok(current) = env!("CARGO_PKG_VERSION").parse() else {
        return ExitCode::FAILURE;
    };
    let args: Vec<String> = env::args_os()
        .skip(1)
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();

    let reply = match args[..] {
        [CHECK] => search(&Network, current, None),
        [DOWNLOAD] => search(&Network, current, Some(&update_folder(root))),
        [INSTALL, digest] => {
            let Ok(digest) = digest.parse::<Digest>() else {
                return ExitCode::FAILURE;
            };
            return install::install_and_reopen(root, digest);
        }
        // Lancé à la main : rien à faire.
        _ => return ExitCode::FAILURE,
    };
    // L'appli a pu se fermer entre-temps : il n'y a alors plus personne à prévenir.
    let _ = writeln!(io::stdout(), "{reply}");
    ExitCode::SUCCESS
}
