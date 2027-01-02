//! Ce qui est gardé d'une ouverture à l'autre : le contenu de « Chiffré » (RG-230), et les mots de passe
//! si je le choisis (RG-236 à RG-239). Jamais les valeurs déchiffrées. Sans egui (RG-19).

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};

use crate::{
    system::{folder::SESSION, safe_file, user_secret},
    tools::ansible_vault::domain::linked::Passwords,
};

pub use portable::PortablePage;

mod portable;

#[cfg(test)]
#[path = "kept_page_test.rs"]
mod kept_page_test;

const TOOL: &str = "ansible-vault";
const PAGE: &str = "page.txt";
const PASSWORDS: &str = "passwords.json";
const TEMPORARY: &str = "writing.tmp";

/// Ces noms sont ceux du fichier.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum KeptPasswords {
    Clear(Passwords),
    /// RG-237 : les mêmes, chiffrés par Windows, en base64.
    Encrypted(String),
}

pub struct KeptPage {
    /// Vide si le dossier de l'appli n'est pas modifiable (RG-41) : rien ne peut être gardé.
    folder: Option<PathBuf>,
}

impl KeptPage {
    pub fn new(root: Option<&Path>) -> Self {
        Self {
            folder: root.map(|root| root.join(SESSION).join(TOOL)),
        }
    }

    pub fn can_keep(&self) -> bool {
        self.folder.is_some()
    }

    /// `None` s'il n'y a rien, ou si le fichier n'est pas lisible.
    pub fn read(&self) -> Option<String> {
        fs::read_to_string(self.folder.as_ref()?.join(PAGE)).ok()
    }

    pub fn write(&self, encrypted: &str) -> io::Result<()> {
        self.replace(PAGE, encrypted.as_bytes())
    }

    fn replace(&self, name: &str, bytes: &[u8]) -> io::Result<()> {
        let folder = self.folder.as_ref().ok_or(io::ErrorKind::NotFound)?;
        safe_file::replace(&folder.join(TEMPORARY), &folder.join(name), bytes)
    }

    fn kept_passwords(&self) -> Option<KeptPasswords> {
        let bytes = fs::read(self.folder.as_ref()?.join(PASSWORDS)).ok()?;
        serde_json::from_slice(&bytes).ok()
    }

    fn is_encrypted(&self) -> Option<bool> {
        let kept = self.kept_passwords()?;
        Some(matches!(kept, KeptPasswords::Encrypted(_)))
    }

    /// RG-237 : `None` aussi si le fichier vient d'un autre compte ou d'un autre PC.
    pub fn read_passwords(&self) -> Option<Passwords> {
        match self.kept_passwords()? {
            KeptPasswords::Clear(passwords) => Some(passwords),
            KeptPasswords::Encrypted(text) => {
                let protected = STANDARD.decode(text).ok()?;
                serde_json::from_slice(&user_secret::unprotect(&protected)?).ok()
            }
        }
    }

    pub fn write_passwords(&self, passwords: Passwords, is_encrypted: bool) -> io::Result<()> {
        let kept = if is_encrypted {
            let Some(protected) = user_secret::protect(&serde_json::to_vec(&passwords)?) else {
                // RG-238 : pas gardé, plutôt qu'écrit en clair.
                self.remove_file(PASSWORDS)?;
                return Ok(());
            };
            KeptPasswords::Encrypted(STANDARD.encode(protected))
        } else {
            KeptPasswords::Clear(passwords)
        };
        self.replace(PASSWORDS, &serde_json::to_vec(&kept)?)
    }

    /// RG-239 : suit un changement de réglage. Déjà dans la bonne forme, le fichier ne change pas. À
    /// convertir mais illisible, il est supprimé.
    pub fn convert_passwords(&self, is_encrypted: bool) -> io::Result<()> {
        if self.is_encrypted() == Some(is_encrypted) {
            return Ok(());
        }
        match self.read_passwords() {
            Some(passwords) => self.write_passwords(passwords, is_encrypted),
            None => self.remove_file(PASSWORDS),
        }
    }

    pub fn remove_passwords(&self) -> io::Result<()> {
        self.remove_file(PASSWORDS)
    }

    /// Déjà absent : rien à faire.
    fn remove_file(&self, name: &str) -> io::Result<()> {
        let Some(folder) = &self.folder else {
            return Ok(());
        };
        match fs::remove_file(folder.join(name)) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }

    /// Rend faux si le contenu est toujours là.
    pub fn remove(&self) -> bool {
        // Les deux sont essayés, même si le premier échoue.
        let results = [PAGE, PASSWORDS].map(|name| self.remove_file(name));
        if let Some(folder) = &self.folder {
            // Refusé par le système s'il reste autre chose.
            let _ = fs::remove_dir(folder);
        }
        results.iter().all(Result::is_ok)
    }
}
