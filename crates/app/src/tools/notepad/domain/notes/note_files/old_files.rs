//! Les notes écrites jusqu'à la version 0.29.0, en `.note` : elles sont renommées en `.ngbmd` à l'ouverture
//! de l'outil (RG-564, RG-565). Sans egui (RG-19).

use std::{
    collections::{BTreeMap, BTreeSet},
    fs, io,
    path::PathBuf,
};

use super::{NoteFiles, ids_with, name_with};
use crate::tools::notepad::domain::notes::note_index::{Index, NoteId};

#[cfg(test)]
#[path = "old_files_test.rs"]
mod old_files_test;

pub(super) const OLD_EXTENSION: &str = "note";

impl NoteFiles {
    /// Le contenu et la date ne changent pas. Rend vrai si des notes ont été renommées.
    pub(super) fn rename_old_files(&self, index: &Index) -> bool {
        let folders = [&self.notes, &self.trash, &self.backups];
        // Une note et sa copie de secours ont le même numéro : elles sont renommées ensemble.
        let mut old: BTreeMap<NoteId, Vec<&PathBuf>> = BTreeMap::new();
        for folder in folders {
            for id in ids_with(folder, OLD_EXTENSION) {
                old.entry(id).or_default().push(folder);
            }
        }
        self.old_names().clear();
        if old.is_empty() {
            return false;
        }
        let taken = folders.map(|folder| ids_with(folder, super::EXTENSION));
        let taken: BTreeSet<NoteId> = taken.into_iter().flatten().collect();
        let all = taken.iter().chain(old.keys()).chain(index.outside.keys());
        let mut last = all.max().copied().unwrap_or_default();
        let mut is_renamed = false;
        for (old_id, folders) in old {
            let id = if taken.contains(&old_id) {
                // RG-565 : une ancienne version de l'appli a réutilisé ce numéro.
                let Some(next) = last.checked_add(1) else {
                    continue;
                };
                last = next;
                next
            } else {
                old_id
            };
            let old_name = name_with(old_id, OLD_EXTENSION);
            if rename_all(&folders, &old_name, &self.file_name(id)).is_ok() {
                is_renamed = true;
            } else {
                // La note garde ce nom jusqu'à la prochaine ouverture.
                self.old_names().insert(id, old_name);
            }
        }
        is_renamed
    }
}

/// Tous les fichiers d'une note, ou aucun.
fn rename_all(folders: &[&PathBuf], old: &str, new: &str) -> io::Result<()> {
    for (at, folder) in folders.iter().enumerate() {
        if let Err(error) = fs::rename(folder.join(old), folder.join(new)) {
            for done in &folders[..at] {
                // Au pire, la note et sa copie de secours seront deux notes : rien n'est perdu.
                let _ = fs::rename(done.join(new), done.join(old));
            }
            return Err(error);
        }
    }
    Ok(())
}
