use std::path::{Path, PathBuf};

use super::*;
use crate::tools::trivy::domain::{
    files::accepted_file::FileKind,
    results::{
        report::{self, Summary},
        version::Ecosystem,
    },
    scan::Failure,
    scan_list::scan_list_test::result,
};

fn answer(name: &str) -> Summary {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/tools/trivy/test_trivy");
    let report = report::read(&folder.join(name), Ecosystem::Npm, Default::default());
    report.expect("readable").summary()
}

/// Une ligne par fichier : son résultat, et la raison d'un échec.
fn list(files: Vec<(Option<Summary>, Option<Problem>)>) -> (ScanList, Vec<EntryId>) {
    let mut list = ScanList::default();
    let mut ids = Vec::new();
    for (index, (summary, problem)) in files.into_iter().enumerate() {
        let file = PathBuf::from(format!("/faux-projet/{index}/package-lock.json"));
        let id = list.find_or_add(&file, FileKind::PackageLock, "latest");
        let entry = list.get_mut(id).expect("added");
        entry.result = summary.map(result);
        entry.problem = problem;
        ids.push(id);
    }
    (list, ids)
}

// RG-319 : les nombres de tous les fichiers. Un échec garde un ancien résultat, qui ne compte pas.
#[test]
fn numbers_are_added_without_old_results() {
    let vulnerable = answer("npm.json");
    let failed = Some(Problem::Failed(Failure::ScanFailed));
    let (list, ids) = list(vec![
        (Some(vulnerable.clone()), None),
        (Some(vulnerable.clone()), None),
        (Some(vulnerable.clone()), failed),
        (None, failed),
    ]);
    let summary = sum_up(&list, &ids);
    assert_eq!((summary.files, summary.failures), (4, 2));
    assert_eq!(summary.critical, 2 * vulnerable.count(Severity::Critical));
    assert_eq!(summary.high, 2 * vulnerable.count(Severity::High));
    assert_eq!(summary.found, 16);
    assert!(!summary.is_clean);
    // Seulement les fichiers de cette série.
    assert_eq!(sum_up(&list, &ids[..1]).found, 8);
}

// RG-255, RG-283, RG-319 : « Aucune vulnérabilité » seulement si tous les fichiers le disent.
#[test]
fn only_clean_files_make_a_clean_series() {
    let clean = || (Some(answer("clean.json")), None);
    let is_clean = |files| {
        let (list, ids) = list(files);
        sum_up(&list, &ids).is_clean
    };
    assert!(is_clean(vec![clean(), clean()]));
    assert!(!is_clean(vec![
        clean(),
        (Some(answer("damaged.json")), None)
    ]));
    let failed = Some(Problem::Failed(Failure::ScanFailed));
    assert!(!is_clean(vec![
        clean(),
        (Some(answer("clean.json")), failed)
    ]));
    let mut incomplete = answer("clean.json");
    incomplete.incomplete = 1;
    assert!(!is_clean(vec![clean(), (Some(incomplete), None)]));
    assert!(!is_clean(Vec::new()));
}
