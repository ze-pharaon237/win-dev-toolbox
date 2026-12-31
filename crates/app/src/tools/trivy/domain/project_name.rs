//! RG-248 : le module d'un fichier, et le nom du projet qu'il donne.

use std::path::{Component, Path};

use super::accepted_file::FileKind;

#[cfg(test)]
#[path = "project_name_test.rs"]
mod project_name_test;

/// Le dossier du fichier. Pour un `.jar`, celui qui contient `build/libs` ou `target`.
pub fn module_of(file: &Path, kind: FileKind) -> &Path {
    let folder = file.parent().unwrap_or(file);
    if kind != FileKind::Jar {
        return folder;
    }
    let mut outputs = folder.ancestors();
    let module = outputs.find_map(|folder| {
        let is_gradle = folder.ends_with("build/libs");
        let output = if is_gradle { folder.parent()? } else { folder };
        let is_output = is_gradle || folder.ends_with("target");
        is_output.then(|| output.parent()).flatten()
    });
    module.unwrap_or(folder)
}

/// Les deux derniers dossiers du module.
pub fn folders_of(module: &Path) -> Vec<String> {
    let folders = module.components().rev();
    let mut names: Vec<_> = folders
        .filter_map(|part| match part {
            Component::Normal(name) => Some(name.to_string_lossy().into_owned()),
            _ => None,
        })
        .take(2)
        .collect();
    names.reverse();
    if names.is_empty() {
        // Un fichier posé à la racine d'un disque.
        names.push(module.display().to_string());
    }
    names
}

/// Par exemple « common.common-test ».
pub fn name_of(module: &Path) -> String {
    folders_of(module).join(".")
}
