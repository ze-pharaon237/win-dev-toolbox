//! RG-60 : les fichiers de langue de l'appli et de chaque outil, tous contrôlés ici.

use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

use toml::{Table, Value};

/// Tous les dossiers `locales/` : celui d'un nouvel outil est contrôlé sans rien changer ici.
fn locale_folders() -> Vec<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut folders = vec![root.join("locales")];
    let tools = fs::read_dir(root.join("src/tools")).expect("readable tools folder");
    let tools = tools.map(|tool| tool.expect("readable entry").path().join("locales"));
    folders.extend(tools.filter(|folder| folder.is_dir()));
    folders
}

/// Chaque texte avec sa place, comme « home/title ».
fn collect(place: &str, value: &Value, texts: &mut BTreeMap<String, String>) {
    match value {
        Value::Table(table) => {
            for (key, value) in table {
                collect(&format!("{place}/{key}"), value, texts);
            }
        }
        Value::Array(items) => {
            for (index, value) in items.iter().enumerate() {
                collect(&format!("{place}/{index}"), value, texts);
            }
        }
        Value::String(text) => drop(texts.insert(place.to_owned(), text.clone())),
        other => panic!("{place} is not a text: {other:?}"),
    }
}

fn texts_of(file: &Path) -> BTreeMap<String, String> {
    let source = fs::read_to_string(file).expect("readable locale file");
    let table: Table = toml::from_str(&source).expect("valid TOML");
    let mut texts = BTreeMap::new();
    collect("", &Value::Table(table), &mut texts);
    texts
}

/// Les mots à remplacer, comme « {count} ».
fn placeholders(text: &str) -> Vec<&str> {
    let parts = text.split('{').skip(1);
    let mut found: Vec<_> = parts.filter_map(|rest| rest.split('}').next()).collect();
    found.sort_unstable();
    found
}

// RG-60 : les mêmes textes dans les deux langues, aucun vide, et les mêmes mots à remplacer.
#[test]
fn both_languages_are_complete() {
    let folders = locale_folders();
    assert!(folders.len() > 4, "{folders:?}");
    for folder in folders {
        let [french, english] = ["fr.toml", "en.toml"].map(|name| texts_of(&folder.join(name)));
        let place = folder.display();
        let keys = [&french, &english].map(|texts| texts.keys().collect::<Vec<_>>());
        assert_eq!(keys[0], keys[1], "{place}");
        for (key, french) in &french {
            let english = &english[key];
            for text in [french, english] {
                assert!(!text.trim().is_empty(), "{place} {key}");
            }
            assert_eq!(placeholders(french), placeholders(english), "{place} {key}");
        }
    }
}

// Le contrôle lui-même : une faute de frappe laisserait tout passer.
#[test]
fn placeholders_are_found() {
    assert_eq!(placeholders("{size} sur {count}"), ["count", "size"]);
    assert!(placeholders("rien").is_empty());
}
