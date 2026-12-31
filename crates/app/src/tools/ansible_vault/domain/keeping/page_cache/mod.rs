//! Le cache chiffré, qui libère la mémoire quand l'outil n'est pas affiché (F-48, RG-210 à RG-213).
//! Sans egui (RG-19).

use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard, PoisonError, TryLockError},
};

use super::page_content::PageContent;
use crate::{
    system::{folder::CACHE, safe_file},
    tools::ansible_vault::domain::vault::encryption::CacheKey,
};

#[cfg(test)]
#[path = "page_cache_test.rs"]
mod page_cache_test;

/// RG-210 : en dessous, rien n'est écrit.
pub const CACHE_THRESHOLD: usize = 1024 * 1024;
const TOOL: &str = "ansible-vault";
const PAGE: &str = "page.cache";
const TEMPORARY: &str = "writing.tmp";

pub struct PageCache {
    /// Vide si le dossier de l'appli n'est pas modifiable (RG-41) : tout reste en mémoire.
    folder: Option<PathBuf>,
    /// RG-211 : une autre à chaque lancement.
    key: CacheKey,
}

impl PageCache {
    /// RG-212 : supprime ce qu'un plantage aurait laissé, même si l'outil n'est jamais ouvert.
    pub fn new(root: Option<&Path>) -> Self {
        let cache = Self {
            folder: root.map(|root| root.join(CACHE).join(TOOL)),
            key: CacheKey::random(),
        };
        cache.remove();
        cache
    }

    /// Un échec est sans gravité : le fichier est illisible sans la clé, et la suppression est refaite à
    /// la fermeture et au lancement suivant. Seuls les fichiers de l'outil sont supprimés, par leur
    /// chemin complet : le contrôle de confidentialité peut ainsi le vérifier (ADR 0011).
    pub fn remove(&self) {
        if let Some(folder) = &self.folder {
            for name in [PAGE, TEMPORARY] {
                let _ = fs::remove_file(folder.join(name));
            }
            // Refusé par le système s'il reste autre chose.
            let _ = fs::remove_dir(folder);
        }
    }

    fn write(&self, content: Vec<u8>) -> io::Result<()> {
        let folder = self.folder.as_ref().ok_or(io::ErrorKind::NotFound)?;
        let sealed = self.key.seal(content);
        safe_file::replace(&folder.join(TEMPORARY), &folder.join(PAGE), &sealed)
    }

    /// `None` si le fichier a disparu ou est abîmé.
    fn read(&self) -> Option<Vec<u8>> {
        let sealed = fs::read(self.folder.as_ref()?.join(PAGE)).ok()?;
        self.key.open(&sealed)
    }
}

/// Où est le contenu de la page pendant que l'outil n'est pas affiché.
enum Place {
    /// RG-213 : aussi quand le cache n'a pas pu être écrit.
    Memory(Box<PageContent>),
    /// Dans le cache. Ses mots de passe sont restés ici (RG-196).
    Disk(Vec<String>),
    /// Déjà repris, ou perdu avec un cache abîmé.
    Nowhere,
}

/// Le contenu d'une page qu'on a quittée. L'interface et le thread de l'outil se le passent.
pub struct AwayPage {
    state: Mutex<AwayState>,
}

struct AwayState {
    place: Place,
    /// Le contenu est revenu, ou est perdu.
    is_back: bool,
}

impl AwayPage {
    pub fn new(content: PageContent) -> Self {
        Self {
            state: Mutex::new(AwayState {
                place: Place::Memory(Box::new(content)),
                is_back: false,
            }),
        }
    }

    fn lock(&self) -> MutexGuard<'_, AwayState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// RG-210 : passe dans le cache, puis libère la mémoire. RG-213 : en cas d'échec, rien ne change.
    pub fn store(&self, cache: &PageCache) {
        let mut state = self.lock();
        state.is_back = false;
        let Place::Memory(content) = &state.place else {
            return;
        };
        let Ok((bytes, passwords)) = content.to_bytes() else {
            return;
        };
        if cache.write(bytes).is_ok() {
            state.place = Place::Disk(passwords);
        }
    }

    /// RG-212 : revient en mémoire, et supprime le cache.
    pub fn restore(&self, cache: &PageCache) {
        let mut state = self.lock();
        if let Place::Disk(passwords) = &state.place {
            let bytes = cache.read();
            let content = bytes.and_then(|bytes| PageContent::from_bytes(&bytes, passwords));
            state.place = content.map_or(Place::Nowhere, |content| Place::Memory(content.into()));
        }
        state.is_back = true;
        cache.remove();
    }

    /// `None` tant que `restore` n'a pas fini. `Some(None)` : RG-213, le contenu est perdu.
    pub fn take(&self) -> Option<Option<PageContent>> {
        // L'interface n'attend jamais : si le thread travaille, elle repassera.
        let mut state = match self.state.try_lock() {
            Ok(state) => state,
            Err(TryLockError::Poisoned(error)) => error.into_inner(),
            Err(TryLockError::WouldBlock) => return None,
        };
        if !state.is_back {
            return None;
        }
        match std::mem::replace(&mut state.place, Place::Nowhere) {
            Place::Memory(content) => Some(Some(*content)),
            _ => Some(None),
        }
    }
}
