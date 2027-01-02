//! RG-649 : sans `Project.toml` à côté d'un `Manifest.toml`, Trivy n'analyse aucune bibliothèque Julia.
//! L'appli en écrit un près de sa copie, qui les cite toutes.

use toml::{Table, Value};

#[cfg(test)]
#[path = "julia_project_test.rs"]
mod julia_project_test;

pub const NAME: &str = "Project.toml";

/// `None` si le `Manifest.toml` est illisible : Trivy ne le lirait pas non plus.
pub fn citing_all(manifest: &str) -> Option<String> {
    let manifest: Table = manifest.parse().ok()?;
    let mut ids = Vec::new();
    collect(&manifest, &mut ids);
    // Trivy ne regarde que les identifiants : les noms sont libres.
    let libraries = ids.into_iter().enumerate();
    let libraries: Table = libraries
        .map(|(index, id)| (format!("library{index}"), Value::from(id)))
        .collect();
    let project = Table::from_iter([("deps".to_owned(), Value::Table(libraries))]);
    Some(project.to_string())
}

/// Les bibliothèques sont à la racine, ou dans « deps » depuis Julia 1.7.
fn collect<'a>(table: &'a Table, ids: &mut Vec<&'a str>) {
    for value in table.values() {
        match value {
            Value::Table(inner) => collect(inner, ids),
            Value::Array(libraries) => {
                let libraries = libraries.iter().filter_map(Value::as_table);
                ids.extend(libraries.filter_map(|library| library.get("uuid")?.as_str()));
            }
            _ => {}
        }
    }
}
