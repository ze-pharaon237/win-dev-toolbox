use super::*;
use Severity::{Critical, High, Low, Medium};

fn one(library: &str, installed: &str, severity: Severity, fixed: &str) -> Vulnerability {
    Vulnerability {
        library: library.to_owned(),
        installed: installed.to_owned(),
        fixed: fixed.to_owned(),
        ..Vulnerability::new("CVE-1", severity)
    }
}

/// Déjà triées, comme le fait la lecture d'un rapport.
fn found() -> Vec<Vulnerability> {
    vec![
        one("b", "1.0", Critical, "1.2"),
        one("a", "1.0", High, ""),
        one("b", "1.0", High, "1.4"),
        one("b", "2.0", High, "2.1"),
        one("a", "1.0", Medium, ""),
        one("b", "1.0", Low, ""),
    ]
}

fn names(groups: &[LibraryGroup]) -> Vec<String> {
    let name = |group: &LibraryGroup| format!("{} {}", group.library, group.installed);
    groups.iter().map(name).collect()
}

// RG-270, RG-310 : la plus grave en premier, et un groupe par version installée.
#[test]
fn libraries_are_grouped_from_the_worst() {
    let filter = SeverityFilter::default();
    let groups = group(&found(), Ecosystem::Java, &filter, FixScope::Visible);
    assert_eq!(names(&groups), ["b 1.0", "a 1.0", "b 2.0"]);
    assert_eq!(groups[0].worst, Critical);
    assert_eq!(groups[0].shown, [0, 2, 5]);
    assert_eq!(groups[0].proposed.as_deref(), Some("1.4"));
    assert_eq!(groups[0].without_fix, 1);
    // RG-271 : sans aucun correctif.
    assert_eq!((&groups[1].proposed, groups[1].without_fix), (&None, 2));
}

// RG-272 : les nombres suivent le filtre, et une bibliothèque vide disparaît.
#[test]
fn groups_follow_the_filter() {
    let mut filter = SeverityFilter::default();
    filter.toggle(High);
    let groups = group(&found(), Ecosystem::Java, &filter, FixScope::Visible);
    assert_eq!(names(&groups), ["b 1.0", "a 1.0"]);
    assert_eq!(groups[0].shown, [0, 5]);
    assert_eq!((groups[1].worst, groups[1].without_fix), (Medium, 1));
    filter.toggle(High);
    assert_eq!(filter, SeverityFilter::default());
    for severity in Severity::FROM_WORST {
        filter.toggle(severity);
    }
    assert!(group(&found(), Ecosystem::Java, &filter, FixScope::All).is_empty());
}

// RG-309 : les vulnérabilités affichées seulement, ou toutes.
#[test]
fn the_proposed_version_follows_the_setting() {
    let mut filter = SeverityFilter::default();
    filter.toggle(High);
    let proposed = |scope| {
        let groups = group(&found(), Ecosystem::Java, &filter, scope);
        // Les nombres suivent toujours le filtre.
        assert_eq!(groups[0].without_fix, 1);
        groups[0].proposed.clone()
    };
    assert_eq!(proposed(FixScope::Visible).as_deref(), Some("1.2"));
    assert_eq!(proposed(FixScope::All).as_deref(), Some("1.4"));
}

// RG-553 : ce qui est cherché s'ajoute au filtre, sans changer la version à installer.
#[test]
fn a_search_never_changes_the_proposed_version() {
    let found = found();
    let filter = SeverityFilter::default();
    let groups = || group(&found, Ecosystem::Java, &filter, FixScope::Visible);
    let mut kept = groups();
    keep(&mut kept, &found, Ecosystem::Java, |one| {
        one.severity == Low
    });
    assert_eq!(names(&kept), ["b 1.0"]);
    assert_eq!((&kept[0].shown[..], kept[0].worst), (&[5][..], Low));
    assert_eq!(kept[0].proposed.as_deref(), Some("1.4"));
    assert_eq!(kept[0].without_fix, 1);

    // RG-270 : la pire de ce qui reste est en premier.
    let mut kept = groups();
    keep(&mut kept, &found, Ecosystem::Java, |one| {
        one.library == "a" || one.severity == Low
    });
    assert_eq!(names(&kept), ["a 1.0", "b 1.0"]);
    keep(&mut kept, &found, Ecosystem::Java, |_| false);
    assert!(kept.is_empty());
}
