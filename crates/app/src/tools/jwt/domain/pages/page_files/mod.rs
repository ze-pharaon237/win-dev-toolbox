//! Les fichiers des pages (RG-131, RG-136, RG-141) : une page à garder est dans `session/jwt/`, une
//! page pas encore gardée dans `.cache/jwt/`. Sans egui (RG-19).
//! Tout ce qui est ici attend le disque : le thread de l'outil s'en charge (RG-142).

use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
};

use super::{
    page::Page,
    page_list::{PageId, PageList},
};
use crate::{
    core::kept_files::KeptFiles,
    system::{
        folder::{CACHE, SESSION},
        safe_file,
    },
};

#[cfg(test)]
#[path = "page_files_test.rs"]
mod page_files_test;

const TOOL: &str = "jwt";
const INDEX: &str = "index.cache";
const TEMPORARY: &str = "writing.tmp";
/// ADR 0016 : l'extension dit si le fichier est gardé pour de bon.
const KEPT: &str = "json";
const NOT_KEPT: &str = "cache";

/// Pourquoi une page ne s'ouvre pas.
#[derive(Debug, PartialEq, Eq)]
pub enum ReadError {
    Missing,
    /// L'erreur d'origine n'est pas gardée : elle peut citer le contenu (RG-15).
    Unreadable,
}

/// Ce qui est trouvé sur le disque à l'ouverture.
pub struct Opening {
    pub list: PageList,
    /// RG-134 : la dernière session ne s'est pas terminée normalement.
    pub is_restored: bool,
    /// RG-124 : le nombre de pages illisibles.
    pub set_aside: usize,
}

/// F-102 : ses pages se copient telles quelles. L'index de `.cache/` est refait (RG-136).
pub struct PortablePages;

impl KeptFiles for PortablePages {
    fn owns(&self, name: &str) -> bool {
        name.starts_with(&format!("{SESSION}/{TOOL}/"))
    }

    fn old_caches(&self) -> &'static [&'static str] {
        &[".cache/jwt"]
    }
}

#[derive(Clone)]
pub struct PageFiles {
    cache: PathBuf,
    session: PathBuf,
}

impl PageFiles {
    /// `root` est le dossier de l'appli, modifiable (RG-41).
    pub fn new(root: &Path) -> Self {
        Self {
            cache: root.join(CACHE).join(TOOL),
            session: root.join(SESSION).join(TOOL),
        }
    }

    /// RG-131 : un numéro, jamais le nom de la page ni un extrait du token.
    fn path(&self, id: PageId, is_kept: bool) -> PathBuf {
        if is_kept {
            self.session.join(format!("{id}.{KEPT}"))
        } else {
            self.cache.join(format!("{id}.{NOT_KEPT}"))
        }
    }

    /// Cherche dans `session/`, puis dans `.cache/`. RG-124 : un fichier illisible est mis de côté.
    pub fn read(&self, id: PageId) -> Result<Page, ReadError> {
        for is_kept in [true, false] {
            let page = match fs::read(self.path(id, is_kept)) {
                Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
                Err(_) => None,
                Ok(bytes) => serde_json::from_slice(&bytes).ok(),
            };
            if page.is_none() {
                self.set_aside(id, is_kept);
            }
            return page.ok_or(ReadError::Unreadable);
        }
        Err(ReadError::Missing)
    }

    /// RG-124 : la version précédente reste entière jusqu'au remplacement. Une page gardée quitte
    /// `.cache/`.
    pub fn write(&self, id: PageId, is_kept: bool, page: &Page) -> io::Result<()> {
        let bytes = serde_json::to_vec(page)?;
        self.replace(&self.path(id, is_kept), &bytes)?;
        if is_kept {
            remove(&self.path(id, false))?;
        }
        Ok(())
    }

    pub fn write_index(&self, list: &PageList) -> io::Result<()> {
        self.replace(&self.cache.join(INDEX), &serde_json::to_vec(list)?)
    }

    fn replace(&self, target: &Path, bytes: &[u8]) -> io::Result<()> {
        safe_file::replace(&self.cache.join(TEMPORARY), target, bytes)
    }

    /// RG-134 : de `.cache/` à `session/`, sans relire la page.
    pub fn keep(&self, id: PageId) -> io::Result<()> {
        fs::create_dir_all(&self.session)?;
        match fs::rename(self.path(id, false), self.path(id, true)) {
            // Elle y est déjà.
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            result => result,
        }
    }

    /// Des deux dossiers.
    pub fn delete(&self, id: PageId) -> io::Result<()> {
        let results = [false, true].map(|is_kept| remove(&self.path(id, is_kept)));
        results.into_iter().collect()
    }

    /// RG-124 : renommée pour ne pas être écrasée.
    fn set_aside(&self, id: PageId, is_kept: bool) {
        let from = self.path(id, is_kept);
        let extension = if is_kept { KEPT } else { NOT_KEPT };
        let mut to = from.with_file_name(format!("{id}.invalid.{extension}"));
        let mut number = 2;
        while to.exists() {
            to = from.with_file_name(format!("{id}.invalid-{number}.{extension}"));
            number += 1;
        }
        // Si elle résiste, elle reste où elle est : son numéro n'est pas redonné.
        let _ = fs::rename(from, to);
    }

    /// Les pages trouvées dans les deux dossiers, par numéro. Une page gardée l'emporte.
    fn scan(&self) -> BTreeMap<PageId, bool> {
        let mut found = BTreeMap::new();
        for (folder, extension, is_kept) in
            [(&self.cache, NOT_KEPT, false), (&self.session, KEPT, true)]
        {
            let entries = fs::read_dir(folder).into_iter().flatten().flatten();
            for entry in entries {
                let name = entry.file_name();
                let id = name
                    .to_str()
                    .and_then(|name| name.strip_suffix(extension)?.strip_suffix('.'))
                    .and_then(|name| name.parse().ok());
                if let Some(id) = id {
                    found.insert(id, is_kept);
                }
            }
        }
        found
    }

    /// RG-141 : lit l'index, sans ouvrir les pages qu'il connaît. RG-136 : ce qui lui manque est
    /// refait à partir des fichiers.
    pub fn open(&self) -> Opening {
        let found = self.scan();
        let index = fs::read(self.cache.join(INDEX)).ok();
        let index = index.and_then(|bytes| serde_json::from_slice::<PageList>(&bytes).ok());
        let was_closed = match &index {
            Some(index) => index.is_closed,
            // Sans index, une page pas encore gardée trahit une fermeture brutale.
            None => found.values().all(|is_kept| *is_kept),
        };
        let mut list = index.unwrap_or_default();
        list.retain(|entry| found.contains_key(&entry.id));
        let mut set_aside = 0;
        for (id, is_kept) in found {
            list.reserve(id);
            if let Some(entry) = list.get_mut(id) {
                entry.is_kept = is_kept;
                continue;
            }
            match self.read(id) {
                Ok(page) => list.insert(id, &page, is_kept, None),
                Err(error) => set_aside += usize::from(error == ReadError::Unreadable),
            }
        }
        list.group_pins();
        list.check_current();
        list.is_closed = false;
        Opening {
            is_restored: !was_closed && list.iter().any(|entry| entry.summary.has_text),
            list,
            set_aside,
        }
    }
}

fn remove(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        result => result,
    }
}
