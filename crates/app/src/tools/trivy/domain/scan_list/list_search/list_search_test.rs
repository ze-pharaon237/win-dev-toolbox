use std::path::Path;

use super::*;
use crate::tools::trivy::domain::{files::accepted_file::FileKind, scan_list::ScanList};

fn list() -> ScanList {
    let mut list = ScanList::default();
    for (file, kind, tag) in [
        (
            "/dev/video/web/package-lock.json",
            FileKind::PackageLock,
            "latest",
        ),
        (
            "/dev/video/web/package-lock.json",
            FileKind::PackageLock,
            "1.0-Stable",
        ),
        ("/dev/video/api/go.mod", FileKind::GoMod, "latest"),
        ("/dev/Outils/calcul/go.mod", FileKind::GoMod, "latest"),
    ] {
        list.find_or_add(Path::new(file), kind, tag);
    }
    list
}

// RG-659 : un dossier, un fichier, un tag, et un chemin avec ou sans espaces.
#[test]
fn what_is_shown_can_be_found() {
    let list = list();
    for (text, count) in [
        ("", 4),
        ("  ", 4),
        ("video", 3),
        ("GO.MOD", 2),
        ("stable", 1),
        ("video/web", 2),
        ("video / web / pack", 2),
        (r"video\api", 1),
        ("outils/", 1),
        ("o/a", 1),
        // Un dossier qui n'est pas affiché.
        ("dev", 0),
        ("web/go.mod", 0),
    ] {
        let search = ListSearch::new(text);
        assert_eq!(list.shown(search.as_ref()).len(), count, "{text:?}");
    }
}

// RG-562, RG-660 : un projet de deux lignes garde son titre quand une seule est trouvée.
#[test]
fn a_search_does_not_change_the_cards() {
    let list = list();
    let search = ListSearch::new("stable");
    let groups = list.groups(search.as_ref());
    assert_eq!(groups.len(), 1);
    assert!(groups[0].title.is_some());
    let project = &groups[0].projects[0];
    assert!(project.has_title() && project.entries.len() == 1);
}
