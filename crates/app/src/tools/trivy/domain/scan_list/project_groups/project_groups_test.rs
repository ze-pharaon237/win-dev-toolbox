use std::path::PathBuf;

use crate::tools::trivy::domain::{
    files::accepted_file::FileKind,
    scan_list::{Fold, Level, ScanList, list_search::ListSearch},
};

pub fn list(files: &[&str]) -> ScanList {
    let mut list = ScanList::default();
    for file in files {
        let file = PathBuf::from(file);
        let kind = FileKind::of(&file).expect("accepted file");
        list.find_or_add(&file, kind, "latest");
    }
    list
}

/// Chaque carte : son titre, puis ce que montre chaque ligne.
pub fn cards(list: &ScanList, search: &str) -> Vec<(Option<String>, Vec<String>)> {
    let search = ListSearch::new(search);
    let groups = list.groups(search.as_ref()).into_iter();
    let lines = |group: &super::Group<'_>| {
        let projects = group.projects.iter();
        let lines = projects.flat_map(|project| {
            let entries = project.entries.iter();
            entries.map(|entry| project.shown_path(Some(entry)))
        });
        lines.collect()
    };
    groups
        .map(|group| {
            let lines = lines(&group);
            (group.title.map(|title| title.name), lines)
        })
        .collect()
}

fn group(title: &str, lines: &[&str]) -> (Option<String>, Vec<String>) {
    let lines = lines.iter().map(|&line| line.to_owned()).collect();
    (
        Some(title.to_owned()).filter(|title| !title.is_empty()),
        lines,
    )
}

// RG-653 : à partir de deux projets, et triés par nom avec les autres cartes.
#[test]
fn projects_of_the_same_folder_are_together() {
    let list = list(&[
        "/dev/video/web/package-lock.json",
        "/dev/seul/front/yarn.lock",
        "/dev/video/api/composer.lock",
        "/dev/Atelier/test/go.mod",
    ]);
    let expected = [
        group("", &["Atelier/test/go.mod"]),
        group("", &["seul/front/yarn.lock"]),
        group(
            "video",
            &["video/api/composer.lock", "video/web/package-lock.json"],
        ),
    ];
    assert_eq!(cards(&list, ""), expected);
}

// RG-654 : avec un seul autre projet, et en premier. RG-653 : un seul niveau de groupe.
#[test]
fn a_file_in_the_folder_of_the_group_comes_first() {
    let list = list(&[
        "/dev/api/go.mod",
        "/dev/video/web/package-lock.json",
        "/dev/video/package-lock.json",
        "/dev/video/composer.lock",
        "/dev/outil/Cargo.lock",
    ]);
    let video = [
        "video/composer.lock",
        "video/package-lock.json",
        "video/web/package-lock.json",
    ];
    let expected = [
        group("dev", &["dev/api/go.mod", "dev/outil/Cargo.lock"]),
        group("video", &video),
    ];
    assert_eq!(cards(&list, ""), expected);
    let groups = list.groups(None);
    let root = &groups[1].projects[0];
    assert!(root.level == Level::GroupRoot && !root.has_title());
}

// RG-655 : le titre compte toutes les lignes. RG-661 : seulement celles qui sont affichées.
#[test]
fn the_title_has_every_shown_line() {
    let list = list(&["/dev/video/web/yarn.lock", "/dev/video/api/go.mod"]);
    let count = |search: &str| {
        let search = ListSearch::new(search);
        let groups = list.groups(search.as_ref());
        let title = groups[0].title.as_ref().expect("a group");
        assert_eq!(list.shown(search.as_ref()).len(), title.entries.len());
        title.entries.len()
    };
    assert_eq!([count(""), count("yarn")], [2, 1]);
}

// RG-657, RG-264 : le chemin est sur le titre du groupe, et non sur ses projets.
#[test]
fn two_groups_with_the_same_name_show_their_path() {
    let list = list(&[
        "/a/demo/api/go.mod",
        "/a/demo/web/yarn.lock",
        "/b/demo/api/go.mod",
        "/b/demo/web/yarn.lock",
    ]);
    let groups = list.groups(None);
    assert_eq!(groups.len(), 2);
    for group in &groups {
        assert!(group.title.as_ref().is_some_and(|title| title.has_twin));
        assert!(
            group
                .projects
                .iter()
                .all(|project| !project.has_twin && project.is_alone)
        );
    }
    assert_eq!(cards(&list, "b/demo").len(), 1);
}

// RG-656 : un groupe replié le reste tant qu'il existe, sans replier le projet du même dossier.
#[test]
fn a_collapsed_group_is_remembered() {
    let mut list = list(&[
        "/dev/video/web/yarn.lock",
        "/dev/video/api/go.mod",
        "/dev/video/go.mod",
    ]);
    let folder = PathBuf::from("/dev/video");
    let group = Fold::Group(folder.clone());
    list.toggle(group.clone());
    let ids: Vec<_> = list.entries().iter().map(|entry| entry.id).collect();
    list.remove(&ids[..1]);
    assert!(list.is_collapsed(&group) && !list.is_collapsed(&Fold::Project(folder)));
    let text = serde_json::to_string(&list).expect("written");
    assert_eq!(serde_json::from_str::<ScanList>(&text).expect("read"), list);
    list.remove(&ids[1..2]);
    assert!(!list.is_collapsed(&group));
}

// RG-656 : une liste de la 0.37.0 ne connaît pas les groupes.
#[test]
fn an_older_list_is_still_read() {
    let old = r#"{"version":1,"next":1,"last_folder":null,"collapsed":["/dev/web"],"entries":[]}"#;
    let list: ScanList = serde_json::from_str(old).expect("readable");
    assert!(list.is_known_version());
    assert!(list.is_collapsed(&Fold::Project(PathBuf::from("/dev/web"))));
}
