//! Restaurer une sauvegarde (F-102, RG-773 à RG-776). Sans egui (RG-19).
//!
//! Tout est d'abord préparé dans `.restore/new/`. Au lancement suivant, avant que l'appli ne lise quoi que ce
//! soit, les anciennes données vont dans `.restore/old/` et les nouvelles prennent leur place. Rien n'est
//! supprimé avant la fin : après une coupure, le lancement d'après reprend là où il en était.

use std::{
    fs::{self, File},
    io,
    path::{Path, PathBuf},
    sync::{Mutex, PoisonError},
    thread,
    time::Duration,
};

use serde::{Deserialize, Serialize};

use super::{
    backup::Owners,
    backup_file::{Backup, Contents, Entry, Failure, Progress, Stop},
    secret::Secret,
    worker::Cancel,
};
use crate::system::{
    folder::{SESSION, SETTINGS_FILE},
    safe_file,
};

#[cfg(test)]
#[path = "restore_test.rs"]
mod restore_test;

/// Hors de `.cache/`, qui peut être supprimé à tout moment (ADR 0016).
pub const FOLDER: &str = ".restore";
const NEW: &str = "new";
const OLD: &str = "old";
/// Il n'existe que si tout est prêt.
const PLAN: &str = "ready.json";
const TEMPORARY: &str = "ready.tmp";

/// Le nettoyage de l'ouverture, encore en cours, effacerait sinon ce qu'une restauration prépare.
static IN_USE: Mutex<()> = Mutex::new(());

/// Ce qui change de place au lancement suivant.
#[derive(Debug, Default, Serialize, Deserialize)]
struct Plan {
    /// Remplacés par ce que contient `new/`.
    replaced: Vec<String>,
    /// Retirés, parce qu'ils parlent des anciennes données.
    removed: Vec<String>,
}

/// RG-773 à RG-776 : contrôle la sauvegarde, et prépare ses fichiers. Les données actuelles ne changent pas.
pub fn prepare(
    backup: &mut Backup,
    password: Option<&Secret>,
    root: &Path,
    owners: &Owners,
    (cancel, progress): (&Cancel, &Progress),
) -> Result<(), Stop> {
    let _in_use = IN_USE.lock().unwrap_or_else(PoisonError::into_inner);
    let folder = root.join(FOLDER);
    remove_folder(&folder)?;
    let result = fill(backup, password, &folder, owners, (cancel, progress));
    if result.is_err() {
        let _ = remove_folder(&folder);
    }
    result
}

/// J'ai annulé, ou l'appli n'a pas pu se fermer : rien ne changera au lancement suivant.
pub fn abandon(root: &Path) -> io::Result<()> {
    let _in_use = IN_USE.lock().unwrap_or_else(PoisonError::into_inner);
    // Le plan d'abord : sans lui, le reste n'est plus lu.
    match fs::remove_file(root.join(FOLDER).join(PLAN)) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
        _ => {}
    }
    remove_folder(&root.join(FOLDER))
}

fn remove_folder(folder: &Path) -> io::Result<()> {
    match fs::remove_dir_all(folder) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

fn fill(
    backup: &mut Backup,
    password: Option<&Secret>,
    folder: &Path,
    owners: &Owners,
    (cancel, progress): (&Cancel, &Progress),
) -> Result<(), Stop> {
    let (_, mut contents) = backup.read(password, cancel, progress)?;
    let new = folder.join(NEW);
    fs::create_dir_all(new.join(SESSION))?;
    while let Some(entry) = contents.next_entry()? {
        let target = target(&new, &entry.name).ok_or(Failure::Outside)?;
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        write(&mut contents, &entry, &target, owners, (cancel, progress))?;
    }
    contents.finish()?;
    let settings = new.join(SETTINGS_FILE);
    if !settings.exists() {
        // Sans réglages dans la sauvegarde, ceux de départ : les actuels sont remplacés aussi.
        File::create(&settings)?;
    }
    for owner in owners {
        owner.arrange(&new)?;
    }
    let caches = owners.iter().flat_map(|owner| owner.old_caches());
    let plan = Plan {
        replaced: [SETTINGS_FILE, SESSION].map(str::to_owned).into(),
        removed: caches.map(|name| (*name).to_owned()).collect(),
    };
    let plan = serde_json::to_vec(&plan).map_err(io::Error::from)?;
    safe_file::replace(&folder.join(TEMPORARY), &folder.join(PLAN), &plan)?;
    Ok(())
}

fn write(
    contents: &mut Contents<'_>,
    entry: &Entry,
    target: &Path,
    owners: &Owners,
    (cancel, progress): (&Cancel, &Progress),
) -> Result<(), Stop> {
    // Le même nom deux fois : ce n'est pas l'appli qui a écrit cette sauvegarde.
    let create = || {
        File::create_new(target).map_err(|error| match error.kind() {
            io::ErrorKind::AlreadyExists => Stop::Failed(Failure::Damaged),
            _ => error.into(),
        })
    };
    let file = if entry.is_sealed {
        let mut content = Vec::new();
        contents.copy(entry.size, &mut content, cancel, progress)?;
        // RG-776 : chiffré avant de toucher le disque.
        let owner = owners.iter().find(|owner| owner.owns(&entry.name));
        let owner = owner.ok_or(Failure::Damaged)?;
        let sealed = owner.put_back(&entry.name, content);
        let sealed = sealed.ok_or(Failure::NotEncrypted)?;
        let mut file = create()?;
        io::Write::write_all(&mut file, &sealed)?;
        file
    } else {
        let mut file = create()?;
        contents.copy(entry.size, &mut file, cancel, progress)?;
        file
    };
    // RG-767 : la liste des notes affiche leur date.
    file.set_modified(entry.modified)?;
    file.sync_all()?;
    Ok(())
}

/// Où va ce fichier. Rien s'il sortirait de `settings.toml` et de `session/`, ou si Windows lirait ce nom
/// autrement (RG-773).
fn target(new: &Path, name: &str) -> Option<PathBuf> {
    if name == SETTINGS_FILE {
        return Some(new.join(name));
    }
    let rest = name.strip_prefix(SESSION)?.strip_prefix('/')?;
    let mut target = new.join(SESSION);
    for part in rest.split('/') {
        let is_strange = |letter: char| letter.is_control() || r#"<>:"\|?*"#.contains(letter);
        if part.is_empty() || part.ends_with(['.', ' ']) || part.contains(is_strange) {
            return None;
        }
        target.push(part);
    }
    Some(target)
}

// --- Au lancement suivant ---

/// Ce que le lancement a trouvé à terminer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ending {
    Nothing,
    Restored,
    /// RG-775 : les anciennes données ont été remises.
    PutBack,
    /// Ni les unes ni les autres ne sont entières à leur place. Ouvrir l'appli en écrirait d'autres.
    Stuck,
}

type Rename<'a> = &'a mut dyn FnMut(&Path, &Path) -> io::Result<()>;

/// À appeler avant de lire la moindre donnée.
pub fn finish(root: &Path) -> Ending {
    finish_with(root, &mut rename_patiently)
}

/// Un antivirus peut garder un fichier ouvert un instant.
fn rename_patiently(from: &Path, to: &Path) -> io::Result<()> {
    for _ in 0..10 {
        if fs::rename(from, to).is_ok() {
            return Ok(());
        }
        thread::sleep(Duration::from_millis(200));
    }
    fs::rename(from, to)
}

fn finish_with(root: &Path, rename: Rename<'_>) -> Ending {
    let folder = root.join(FOLDER);
    let Ok(plan) = fs::read(folder.join(PLAN)) else {
        return Ending::Nothing;
    };
    let Ok(plan) = serde_json::from_slice::<Plan>(&plan) else {
        // Il a été changé à la main : rien n'a encore bougé.
        let _ = fs::remove_file(folder.join(PLAN));
        return Ending::PutBack;
    };
    let places = Places { root, folder };
    let ending = if places.swap(&plan, rename).is_ok() {
        Ending::Restored
    } else if places.put_back(&plan, rename).is_ok() {
        Ending::PutBack
    } else {
        return Ending::Stuck;
    };
    // À partir d'ici, `clean` peut supprimer le reste.
    if fs::remove_file(places.folder.join(PLAN)).is_err() {
        return Ending::Stuck;
    }
    ending
}

/// Ce qui reste d'une restauration finie ou abandonnée. Parfois long : hors du fil de l'interface.
pub fn clean(root: &Path) {
    let _in_use = IN_USE.lock().unwrap_or_else(PoisonError::into_inner);
    let folder = root.join(FOLDER);
    if !folder.join(PLAN).exists() {
        let _ = remove_folder(&folder);
    }
}

struct Places<'a> {
    root: &'a Path,
    folder: PathBuf,
}

impl Places<'_> {
    fn of(&self, name: &str) -> [PathBuf; 3] {
        [
            self.root.join(name),
            self.folder.join(NEW).join(name),
            self.folder.join(OLD).join(name),
        ]
    }

    /// Peut être repris à n'importe quelle étape : l'endroit où est chaque élément dit ce qui reste à faire.
    fn swap(&self, plan: &Plan, rename: Rename<'_>) -> io::Result<()> {
        for name in &plan.replaced {
            let [current, new, old] = self.of(name);
            if !new.exists() {
                continue;
            }
            if current.exists() {
                move_to(&current, &old, rename)?;
            }
            move_to(&new, &current, rename)?;
        }
        for name in &plan.removed {
            let [current, _, old] = self.of(name);
            if current.exists() && !old.exists() {
                move_to(&current, &old, rename)?;
            }
        }
        Ok(())
    }

    fn put_back(&self, plan: &Plan, rename: Rename<'_>) -> io::Result<()> {
        for name in &plan.removed {
            let [current, _, old] = self.of(name);
            if old.exists() && !current.exists() {
                move_to(&old, &current, rename)?;
            }
        }
        for name in plan.replaced.iter().rev() {
            let [current, new, old] = self.of(name);
            // Les nouvelles données sont en place : elles repartent d'abord.
            if current.exists() && !new.exists() {
                move_to(&current, &new, rename)?;
            }
            if old.exists() {
                move_to(&old, &current, rename)?;
            }
        }
        Ok(())
    }
}

fn move_to(from: &Path, to: &Path, rename: Rename<'_>) -> io::Result<()> {
    if let Some(parent) = to.parent() {
        fs::create_dir_all(parent)?;
    }
    rename(from, to)
}
