//! Les mots de passe gardés, dans une sauvegarde de l'appli (F-101, F-102). Chiffrés avec le compte Windows,
//! ils seraient illisibles sur un autre PC. Ils le redeviennent toujours à la restauration (RG-776) : en
//! clair, ils ne suivraient plus le réglage de RG-237.

use std::{fs, io, path::Path};

use base64::{Engine as _, engine::general_purpose::STANDARD};

use super::{KeptPasswords, PASSWORDS, SESSION, TOOL};
use crate::{
    core::kept_files::{KeptFiles, Sealing, TakenOut},
    system::user_secret,
};

pub struct PortablePage;

fn is_passwords(name: &str) -> bool {
    name == format!("{SESSION}/{TOOL}/{PASSWORDS}")
}

/// Les mots de passe chiffrés de ce fichier, une fois déchiffrés.
fn read(path: &Path) -> Option<KeptPasswords> {
    let KeptPasswords::Encrypted(text) = serde_json::from_slice(&fs::read(path).ok()?).ok()? else {
        return None;
    };
    let clear = user_secret::unprotect(&STANDARD.decode(text).ok()?)?;
    Some(KeptPasswords::Clear(serde_json::from_slice(&clear).ok()?))
}

impl KeptFiles for PortablePage {
    fn owns(&self, name: &str) -> bool {
        name.starts_with(&format!("{SESSION}/{TOOL}/"))
    }

    fn sealing(&self, name: &str, path: &Path) -> Option<Sealing> {
        let is_sealed = is_passwords(name) && read(path).is_some();
        is_sealed.then_some(Sealing { method: None })
    }

    fn take_out(
        &self,
        name: &str,
        path: &Path,
        _keeps_encryption: bool,
    ) -> io::Result<Option<TakenOut>> {
        // Illisible ici aussi : copié tel quel.
        let Some(passwords) = is_passwords(name).then(|| read(path)).flatten() else {
            return Ok(None);
        };
        Ok(Some(TakenOut {
            content: serde_json::to_vec(&passwords)?,
            is_sealed: true,
        }))
    }

    fn put_back(&self, name: &str, content: Vec<u8>) -> Option<Vec<u8>> {
        let KeptPasswords::Clear(passwords) = serde_json::from_slice(&content).ok()? else {
            return None;
        };
        let clear = serde_json::to_vec(&passwords).ok()?;
        let protected = STANDARD.encode(user_secret::protect(&clear)?);
        let sealed = serde_json::to_vec(&KeptPasswords::Encrypted(protected)).ok();
        sealed.filter(|_| is_passwords(name))
    }

    fn old_caches(&self) -> &'static [&'static str] {
        &[".cache/ansible-vault"]
    }
}
