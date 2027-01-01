//! F-88 : les projets qui sont dans le même dossier, réunis sous son nom.

use std::{
    cmp::Reverse,
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

use super::{Level, Project, list_search::ListSearch};

#[cfg(test)]
#[path = "project_groups_test.rs"]
mod project_groups_test;

/// Une carte de la liste.
pub struct Group<'a> {
    /// RG-655 : le dossier commun, comme un projet qui aurait toutes les lignes du groupe. Vide pour un
    /// projet seul.
    pub title: Option<Project<'a>>,
    pub projects: Vec<Project<'a>>,
}

impl<'a> Group<'a> {
    /// RG-659 : ne garde que les lignes trouvées.
    pub(super) fn keep(&mut self, search: &ListSearch) {
        for project in &mut self.projects {
            let mut entries = std::mem::take(&mut project.entries);
            entries.retain(|entry| search.keeps(project, entry));
            project.entries = entries;
        }
        self.projects.retain(|project| !project.entries.is_empty());
        if let Some(title) = &mut self.title {
            title.entries = all_entries(&self.projects);
        }
    }

    fn sort_key(&self) -> (String, String) {
        let name = self.title.as_ref().or(self.projects.first());
        let name = name.map_or("", |project| &project.name);
        (name.to_lowercase(), name.to_owned())
    }

    /// RG-654 : le dossier du groupe d'abord. RG-653 : son nom n'est pas répété.
    fn under(folder: &'a Path, mut projects: Vec<Project<'a>>) -> Self {
        let name = folder.file_name().unwrap_or(folder.as_os_str());
        let name = name.to_string_lossy().into_owned();
        projects.sort_by_key(|project| project.module != folder);
        for project in &mut projects {
            // Son dossier le distingue déjà d'un autre du même nom (RG-657).
            project.has_twin = false;
            project.is_alone = project.entries.len() == 1;
            project.group_name = Some(name.clone());
            if project.module == folder {
                project.level = Level::GroupRoot;
                project.folders.clear();
            } else {
                project.level = Level::InGroup;
                let other_folders = project.folders.len().saturating_sub(1);
                project.folders.drain(..other_folders);
            }
        }
        let title = Project {
            module: folder,
            folders: vec![name.clone()],
            name,
            has_twin: false,
            twin_path: None,
            level: Level::GroupTitle,
            group_name: None,
            is_alone: false,
            entries: all_entries(&projects),
        };
        Self {
            title: Some(title),
            projects,
        }
    }
}

fn all_entries<'a>(projects: &[Project<'a>]) -> Vec<&'a super::Entry> {
    let entries = projects.iter().flat_map(|project| &project.entries);
    entries.copied().collect()
}

/// RG-653, RG-654 : le dossier du groupe de chaque projet qui en a un.
fn folders_by_module<'a>(modules: &BTreeSet<&'a Path>) -> BTreeMap<&'a Path, &'a Path> {
    let mut children: BTreeMap<&Path, Vec<&Path>> = BTreeMap::new();
    for module in modules {
        if let Some(parent) = module.parent() {
            children.entry(parent).or_default().push(module);
        }
    }
    let mut children: Vec<_> = children.into_iter().collect();
    // Du plus profond au moins profond : un projet qui a ses propres modules reste avec eux.
    children.sort_by_key(|(parent, _)| Reverse(parent.components().count()));
    let mut folders = BTreeMap::new();
    for (parent, mut modules_inside) in children {
        modules_inside.retain(|module| !folders.contains_key(module));
        if modules.contains(parent) && !modules_inside.is_empty() {
            modules_inside.push(parent);
        }
        if modules_inside.len() > 1 {
            folders.extend(modules_inside.into_iter().map(|module| (module, parent)));
        }
    }
    folders
}

/// Triés par nom, comme les projets (RG-262).
pub(super) fn of(projects: Vec<Project<'_>>) -> Vec<Group<'_>> {
    let modules = projects.iter().map(|project| project.module).collect();
    let folders = folders_by_module(&modules);
    let mut members: BTreeMap<&Path, Vec<Project<'_>>> = BTreeMap::new();
    let mut groups = Vec::new();
    for project in projects {
        match folders.get(project.module) {
            Some(folder) => members.entry(folder).or_default().push(project),
            None => groups.push(Group {
                title: None,
                projects: vec![project],
            }),
        }
    }
    let titled = members.into_iter();
    groups.extend(titled.map(|(folder, projects)| Group::under(folder, projects)));
    groups.sort_by_cached_key(Group::sort_key);
    mark_twins(&mut groups);
    groups
}

/// RG-657
fn mark_twins(groups: &mut [Group<'_>]) {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for title in groups.iter().filter_map(|group| group.title.as_ref()) {
        *counts.entry(title.name.clone()).or_default() += 1;
    }
    for group in groups {
        let Some(title) = &mut group.title else {
            continue;
        };
        if counts[&title.name] > 1 {
            title.has_twin = true;
            title.twin_path = Some(title.module);
        }
        for project in &mut group.projects {
            project.twin_path = title.twin_path;
        }
    }
}
