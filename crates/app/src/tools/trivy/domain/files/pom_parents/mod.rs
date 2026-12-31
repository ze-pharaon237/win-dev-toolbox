//! RG-282 : les `pom.xml` parents d'un `pom.xml`. Sans eux, Trivy ne trouve pas toutes les versions.

use std::{
    fs, io,
    path::{Component, Path, PathBuf},
};

#[cfg(test)]
#[path = "pom_parents_test.rs"]
mod pom_parents_test;

const POM: &str = "pom.xml";
/// Celui de Maven, quand rien n'est écrit.
const DEFAULT_PARENT: &str = "../pom.xml";

/// Le fichier, puis ses parents présents sur le PC, du plus proche au plus lointain. Un parent absent
/// n'est pas une erreur : il est souvent dans un dépôt Maven.
pub fn with_parents(pom: &Path) -> io::Result<Vec<PathBuf>> {
    let mut found = vec![without_dots(pom)];
    let mut text = fs::read(pom)?;
    while let Some(parent) = parent_path(&String::from_utf8_lossy(&text)) {
        let current = &found[found.len() - 1];
        let mut path = without_dots(&current.with_file_name("").join(parent));
        if path.is_dir() {
            path.push(POM);
        }
        // Deux fichiers qui se désignent l'un l'autre : on s'arrête.
        if found.contains(&path) {
            break;
        }
        let Ok(content) = fs::read(&path) else { break };
        text = content;
        found.push(path);
    }
    Ok(found)
}

/// Retire les « .. » sans regarder le disque : un chemin réseau garde ainsi la même forme.
fn without_dots(path: &Path) -> PathBuf {
    let mut clean = PathBuf::new();
    for part in path.components() {
        match part {
            Component::ParentDir => {
                clean.pop();
            }
            Component::CurDir => {}
            other => clean.push(other),
        }
    }
    clean
}

/// Le chemin du parent, tel qu'il est écrit. `None` : pas de parent.
fn parent_path(xml: &str) -> Option<String> {
    let mut open: Vec<&str> = Vec::new();
    let mut has_parent = false;
    let mut rest = xml;
    while let Some(start) = rest.find('<') {
        let (before, tag) = rest.split_at(start);
        if open == ["project", "parent", "relativePath"] && !before.trim().is_empty() {
            return Some(before.trim().to_owned());
        }
        // Ces blocs peuvent contenir des balises, qui n'en sont pas.
        let skipped = [("<!--", "-->"), ("<![CDATA[", "]]>"), ("<?", "?>")];
        if let Some((_, end)) = skipped.iter().find(|(start, _)| tag.starts_with(start)) {
            rest = &tag[tag.find(end)? + end.len()..];
            continue;
        }
        let end = tag.find('>')?;
        let inside = &tag[1..end];
        rest = &tag[end + 1..];
        if inside.starts_with('/') {
            if open == ["project", "parent"] {
                return Some(DEFAULT_PARENT.to_owned());
            }
            open.pop();
        } else if !inside.starts_with('!') && !inside.ends_with('/') {
            open.push(inside.split_whitespace().next().unwrap_or_default());
            has_parent |= open == ["project", "parent"];
        }
    }
    // Un fichier coupé au milieu de son bloc « parent ».
    has_parent.then(|| DEFAULT_PARENT.to_owned())
}
