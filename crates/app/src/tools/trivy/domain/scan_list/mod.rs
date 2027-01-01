//! La liste des scans, en mémoire : ses lignes, ses projets et leur ordre (F-53). `kept_scans.rs` la garde
//! sur le disque.

use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::{
    files::{accepted_file::FileKind, project_name, tag},
    results::report::{Severity, Summary},
    scan::{Failure, OldBase},
};

pub mod kept_scans;

#[cfg(test)]
#[path = "scan_list_test.rs"]
pub mod scan_list_test;

/// Version du fichier de la liste.
const VERSION: u32 = 1;

pub type EntryId = u64;

/// Une ligne : un fichier et son tag (RG-265). Ces noms sont ceux du fichier gardé : ils ne changent plus.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub id: EntryId,
    /// Le chemin d'origine.
    pub file: PathBuf,
    pub kind: FileKind,
    pub tag: String,
    pub copy: Option<KeptCopy>,
    pub result: Option<KeptResult>,
    /// Pourquoi le dernier scan n'a rien donné.
    pub problem: Option<Problem>,
}

/// La copie, dans son propre dossier.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeptCopy {
    pub number: u64,
    /// Dans ce dossier : un `pom.xml` y est rangé avec ses parents (RG-282).
    pub place: PathBuf,
    pub bytes: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeptResult {
    pub number: u64,
    pub bytes: u64,
    pub scanned_at: DateTime<Utc>,
    pub summary: Summary,
    /// RG-254
    pub old_bases: Vec<OldBase>,
    /// RG-278 : le résultat complet est abîmé ou absent.
    pub is_unreadable: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Problem {
    Cancelled,
    Crashed,
    Failed(Failure),
}

/// Ce qu'affiche une ligne, hors d'une série en cours.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// Des vulnérabilités, dont la pire gravité.
    Found(Severity),
    Clean,
    /// RG-255
    NotAnalyzed,
    /// RG-283, RG-639 : rien trouvé, mais il manque des bibliothèques.
    Incomplete,
    ToRescan,
    NoResult(Problem),
}

impl Entry {
    pub fn file_name(&self) -> String {
        let name = self.file.file_name().unwrap_or_default();
        name.to_string_lossy().into_owned()
    }

    /// RG-650 : celui du vrai fichier, jamais celui de la copie.
    pub fn original_folder(&self) -> Option<&Path> {
        self.file.parent()
    }

    pub fn state(&self) -> State {
        let result = self.result.as_ref();
        match (result.filter(|result| !result.is_unreadable), self.problem) {
            (Some(result), _) => result.summary.state(),
            (None, Some(problem)) if self.result.is_none() => State::NoResult(problem),
            (None, _) => State::ToRescan,
        }
    }

    /// RG-289 : la copie et le résultat.
    pub fn bytes(&self) -> u64 {
        self.copy_bytes() + self.result_bytes()
    }

    pub fn copy_bytes(&self) -> u64 {
        self.copy.as_ref().map_or(0, |copy| copy.bytes)
    }

    pub fn result_bytes(&self) -> u64 {
        self.result.as_ref().map_or(0, |result| result.bytes)
    }

    /// Par exemple « common.common-test:latest ».
    pub fn project_and_tag(&self) -> String {
        format!("{}:{}", project_name::name_of(self.module()), self.tag)
    }

    /// RG-552 : pour l'afficher « dossier / module ».
    pub fn folders(&self) -> Vec<String> {
        project_name::folders_of(self.module())
    }

    fn module(&self) -> &Path {
        project_name::module_of(&self.file, self.kind)
    }
}

impl Summary {
    pub fn state(&self) -> State {
        let worst = Severity::FROM_WORST
            .into_iter()
            .find(|&severity| self.count(severity) > 0);
        match worst {
            Some(severity) => State::Found(severity),
            None if !self.is_analyzed => State::NotAnalyzed,
            None if self.is_incomplete() => State::Incomplete,
            None => State::Clean,
        }
    }
}

/// Un groupe de la liste (RG-262).
pub struct Project<'a> {
    /// RG-264 : c'est son dossier qui distingue un projet, pas son nom.
    pub module: &'a Path,
    pub name: String,
    /// RG-552 : le même nom, dossier par dossier.
    pub folders: Vec<String>,
    /// RG-264 : un autre projet a le même nom.
    pub has_twin: bool,
    pub entries: Vec<&'a Entry>,
}

impl Project<'_> {
    pub fn bytes(&self) -> u64 {
        self.entries.iter().map(|entry| entry.bytes()).sum()
    }

    /// RG-263 : la pire gravité de ses lignes. « Aucune vulnérabilité » seulement si toutes le disent.
    pub fn state(&self) -> State {
        let states = self.entries.iter().map(|entry| entry.state());
        states
            .min_by_key(|state| match state {
                State::Found(severity) => *severity as usize,
                State::NotAnalyzed => 10,
                State::Incomplete => 11,
                State::ToRescan => 12,
                State::NoResult(_) => 13,
                State::Clean => 14,
            })
            .unwrap_or(State::ToRescan)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScanList {
    version: u32,
    /// Le prochain numéro d'une ligne, d'une copie ou d'un résultat. Jamais réutilisé.
    next: u64,
    /// RG-277
    pub last_folder: Option<PathBuf>,
    /// RG-277 : les projets repliés, par leur dossier.
    collapsed: BTreeSet<PathBuf>,
    entries: Vec<Entry>,
}

impl Default for ScanList {
    fn default() -> Self {
        Self {
            version: VERSION,
            next: 1,
            last_folder: None,
            collapsed: BTreeSet::new(),
            entries: Vec::new(),
        }
    }
}

impl ScanList {
    pub fn is_known_version(&self) -> bool {
        self.version == VERSION
    }

    pub fn new_number(&mut self) -> u64 {
        let number = self.next;
        self.next += 1;
        number
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub fn entries_mut(&mut self) -> &mut [Entry] {
        &mut self.entries
    }

    pub fn get(&self, id: EntryId) -> Option<&Entry> {
        self.entries.iter().find(|entry| entry.id == id)
    }

    pub fn get_mut(&mut self, id: EntryId) -> Option<&mut Entry> {
        self.entries.iter_mut().find(|entry| entry.id == id)
    }

    /// RG-265 : la ligne de ce fichier avec ce tag, ajoutée si elle n'existe pas.
    pub fn find_or_add(&mut self, file: &Path, kind: FileKind, tag: &str) -> EntryId {
        let mut entries = self.entries.iter();
        if let Some(entry) = entries.find(|entry| entry.file == file && entry.tag == tag) {
            return entry.id;
        }
        // RG-562 : ce projet tenait sur une ligne, sans rien à déplier. Il ne doit pas la cacher.
        let module = project_name::module_of(file, kind);
        let same = self.entries.iter().filter(|entry| entry.module() == module);
        if same.count() == 1 {
            self.collapsed.remove(module);
        }
        let id = self.new_number();
        self.entries.push(Entry {
            id,
            file: file.to_owned(),
            kind,
            tag: tag.to_owned(),
            copy: None,
            result: None,
            problem: None,
        });
        id
    }

    pub fn remove(&mut self, ids: &[EntryId]) {
        self.entries.retain(|entry| !ids.contains(&entry.id));
        let modules: BTreeSet<_> = self.entries.iter().map(Entry::module).collect();
        self.collapsed
            .retain(|module| modules.contains(module.as_path()));
    }

    pub fn is_collapsed(&self, module: &Path) -> bool {
        self.collapsed.contains(module)
    }

    pub fn toggle(&mut self, module: &Path) {
        if !self.collapsed.remove(module) {
            self.collapsed.insert(module.to_owned());
        }
    }

    /// RG-262 : triés par nom, puis par tag dans chaque projet.
    pub fn projects(&self) -> Vec<Project<'_>> {
        let mut modules: BTreeMap<&Path, Vec<&Entry>> = BTreeMap::new();
        for entry in &self.entries {
            modules.entry(entry.module()).or_default().push(entry);
        }
        let mut projects: Vec<_> = modules
            .into_iter()
            .map(|(module, mut entries)| {
                entries.sort_by(|a, b| {
                    tag::newest_first(&a.tag, &b.tag).then_with(|| a.file.cmp(&b.file))
                });
                Project {
                    module,
                    name: project_name::name_of(module),
                    folders: project_name::folders_of(module),
                    has_twin: false,
                    entries,
                }
            })
            .collect();
        // Le tri garde l'ordre des dossiers entre deux projets de même nom.
        projects.sort_by_cached_key(|project| (project.name.to_lowercase(), project.name.clone()));
        for index in 1..projects.len() {
            if projects[index - 1].name == projects[index].name {
                projects[index - 1].has_twin = true;
                projects[index].has_twin = true;
            }
        }
        projects
    }
}
