use super::*;
use crate::tools::trivy::domain::{
    files::skipped_part::{SkipReason, SkippedPart},
    results::{report, version::Ecosystem},
};

const LOCK: &str = "package-lock.json";

/// Une ligne avec un résultat, dont le résumé vient d'une vraie réponse de Trivy.
pub fn result(summary: Summary) -> KeptResult {
    KeptResult {
        number: 1,
        bytes: 5,
        scanned_at: Utc::now(),
        summary,
        old_bases: Vec::new(),
        is_unreadable: false,
    }
}

fn clean() -> Summary {
    let mut summary = Summary::default();
    summary.is_analyzed = true;
    summary
}

fn vulnerable() -> Summary {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/tools/trivy/test_trivy/npm.json");
    let report = report::read(&path, Ecosystem::Npm, BTreeSet::new()).expect("readable");
    report.summary()
}

fn add(list: &mut ScanList, file: &str, tag: &str) -> EntryId {
    let kind = FileKind::of(Path::new(file)).expect("accepted file");
    list.find_or_add(Path::new(file), kind, tag)
}

// RG-262 : par nom, puis `latest`, `1.10` et `1.9`.
#[test]
fn projects_and_tags_are_sorted() {
    let mut list = ScanList::default();
    for (file, tag) in [
        ("/dev/web/front/package-lock.json", "1.9"),
        ("/dev/web/front/package-lock.json", "1.10"),
        ("/dev/web/front/package-lock.json", "latest"),
        ("/dev/Api/core/build/libs/core.jar", "latest"),
        ("/dev/Api/core/gradle.lockfile", "latest"),
    ] {
        add(&mut list, file, tag);
    }
    let projects = list.projects();
    let names: Vec<_> = projects.iter().map(|project| &*project.name).collect();
    assert_eq!(names, ["Api.core", "web.front"]);
    // Un `.jar` compilé et le fichier de son module sont dans le même projet.
    assert_eq!(projects[0].entries.len(), 2);
    let tags = projects[1].entries.iter().map(|entry| &*entry.tag);
    assert_eq!(tags.collect::<Vec<_>>(), ["latest", "1.10", "1.9"]);
}

// RG-264
#[test]
fn two_folders_with_the_same_name_stay_apart() {
    let mut list = ScanList::default();
    add(&mut list, "/a/demo/api/pom.xml", "latest");
    add(&mut list, "/b/demo/api/pom.xml", "latest");
    add(&mut list, "/b/demo/front/package-lock.json", "latest");
    let projects = list.projects();
    let twins: Vec<_> = projects.iter().map(|project| project.has_twin).collect();
    assert_eq!(twins, [true, true, false]);
    assert_ne!(projects[0].module, projects[1].module);
}

// RG-265
#[test]
fn the_same_file_and_tag_give_one_line() {
    let mut list = ScanList::default();
    let file = "/dev/front/package-lock.json";
    let first = add(&mut list, file, "latest");
    assert_eq!(add(&mut list, file, "latest"), first);
    assert_ne!(add(&mut list, file, "1.0"), first);
    assert_eq!(list.entries().len(), 2);
}

// RG-263 : la pire gravité. RG-255, RG-283 : un projet n'est sain que si toutes ses lignes le sont.
#[test]
fn a_project_shows_its_worst_line() {
    let mut list = ScanList::default();
    let ids = ["1.0", "2.0", "3.0"].map(|tag| add(&mut list, "/dev/web/pom.xml", tag));
    let mut set = |index: usize, summary: Summary| {
        list.get_mut(ids[index]).expect("a line").result = Some(result(summary));
        list.projects()[0].state()
    };
    assert_eq!(set(0, clean()), State::ToRescan);
    set(1, clean());
    assert_eq!(set(2, clean()), State::Clean);
    let mut incomplete = clean();
    incomplete.incomplete = 2;
    assert_eq!(set(2, incomplete), State::Incomplete);
    // RG-640 : il en manque, sans savoir combien.
    let mut skipped = clean();
    skipped.skipped = Some(SkippedPart {
        reason: SkipReason::OldGoMod,
        libraries: 0,
    });
    assert_eq!(set(2, skipped), State::Incomplete);
    assert_eq!(set(1, Summary::default()), State::NotAnalyzed);
    let worst = vulnerable();
    assert!(matches!(worst.state(), State::Found(_)));
    assert_eq!(set(0, worst.clone()), worst.state());
}

// RG-278, RG-288 : l'ancien résultat reste visible après un échec, sauf s'il est illisible.
#[test]
fn a_line_keeps_its_old_result_after_a_failure() {
    let mut list = ScanList::default();
    let id = add(&mut list, "/dev/web/pom.xml", "latest");
    let entry = list.get_mut(id).expect("a line");
    assert_eq!(entry.state(), State::ToRescan);
    let problem = Problem::Failed(Failure::ScanFailed);
    entry.problem = Some(problem);
    assert_eq!(entry.state(), State::NoResult(problem));
    entry.result = Some(result(clean()));
    assert_eq!(entry.state(), State::Clean);
    entry.result = entry.result.take().map(|result| KeptResult {
        is_unreadable: true,
        ..result
    });
    assert_eq!(entry.state(), State::ToRescan);
}

// RG-562 : un projet replié, puis réduit à une ligne, montre le fichier qu'il reçoit ensuite.
#[test]
fn a_project_of_one_line_never_hides_a_new_file() {
    let mut list = ScanList::default();
    let file = "/dev/web/package-lock.json";
    let first = add(&mut list, file, "latest");
    let second = add(&mut list, file, "1.0");
    let fold = Fold::Project(PathBuf::from("/dev/web"));
    list.toggle(fold.clone());
    // Deux lignes repliées le restent.
    add(&mut list, file, "2.0");
    assert!(list.is_collapsed(&fold));
    list.remove(&[first, second]);
    assert!(list.is_collapsed(&fold));
    add(&mut list, file, "3.0");
    assert!(!list.is_collapsed(&fold));
}

// RG-277 : les projets repliés. Un projet supprimé n'y reste pas.
#[test]
fn collapsed_projects_are_remembered() {
    let mut list = ScanList::default();
    let id = add(&mut list, &format!("/dev/web/{LOCK}"), "latest");
    let fold = Fold::Project(PathBuf::from("/dev/web"));
    list.toggle(fold.clone());
    assert!(list.is_collapsed(&fold));
    let text = serde_json::to_string(&list).expect("written");
    let read: ScanList = serde_json::from_str(&text).expect("read");
    assert_eq!(read, list);
    list.remove(&[id]);
    assert!(!list.is_collapsed(&fold));
    assert!(list.projects().is_empty());
}

// RG-277 : un résumé gardé par la 0.36.0, qui ne connaissait pas ce que Trivy saute.
#[test]
fn an_older_summary_is_still_read() {
    let old = r#"{"is_analyzed":true,"counts":[0,0,0,0,0],"fixable":0,"incomplete":0}"#;
    let summary: Summary = serde_json::from_str(old).expect("readable");
    assert_eq!(summary, clean());
    assert_eq!(summary.state(), State::Clean);
}
