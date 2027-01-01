use super::*;
use crate::{
    test_bench::TestFolder,
    tools::trivy::{
        domain::{
            files::{
                accepted_file::FileKind,
                skipped_part::{SkipReason, SkippedPart},
            },
            scan::{StagedCopy, Success},
            scan_list::State,
        },
        fake_trivy_test::{CLEAN, VULNERABLE},
    },
};

struct Bench {
    test: TestFolder,
    scans: KeptScans,
}

impl Bench {
    fn new() -> Self {
        let test = TestFolder::new();
        let (scans, opening) = KeptScans::open(test.path().join("trivy"));
        assert_eq!(opening, Opening::New);
        Self { test, scans }
    }

    fn reopen(&mut self) -> Opening {
        let (scans, opening) = KeptScans::open(self.test.path().join("trivy"));
        self.scans = scans;
        opening
    }

    fn add(&self, name: &str) -> EntryId {
        let file = Path::new("/dev/web").join(name);
        let kind = FileKind::of(&file).expect("accepted file");
        self.scans.list().find_or_add(&file, kind, "latest")
    }

    /// Range un scan. `content` : la copie, ou rien si elle est déjà gardée.
    fn keep(&self, id: EntryId, report: &str, content: Option<&str>) -> io::Result<()> {
        let temporary = self.test.path().join("scan");
        let folder = temporary.join("file");
        fs::create_dir_all(&folder).expect("folder created");
        let place = Path::new("api.jar");
        fs::write(folder.join(place), content.unwrap_or_default()).expect("copy written");
        let answer = temporary.join("report.json");
        fs::write(&answer, report).expect("report written");
        let success = Success {
            report: report::read(&answer, Ecosystem::Npm, BTreeSet::new()).expect("a report"),
            old_bases: Vec::new(),
        };
        let copy = content.map(|content| StagedCopy {
            folder: &folder,
            place,
            bytes: content.len() as u64,
        });
        let staged = Staged {
            copy,
            report: &answer,
            success: &success,
        };
        let kept = self.scans.keep(id, &staged);
        let _ = fs::remove_dir_all(&temporary);
        kept
    }

    fn entry(&self, id: EntryId) -> Entry {
        self.scans.list().get(id).expect("a line").clone()
    }

    fn copy(&self, id: EntryId) -> String {
        let path = self.scans.copy_of(&self.entry(id)).expect("a copy");
        fs::read_to_string(path).expect("readable")
    }

    /// Le nombre de copies et de résultats sur le disque.
    fn files(&self) -> (usize, usize) {
        let count = |folder: PathBuf| fs::read_dir(folder).map_or(0, Iterator::count);
        (
            count(self.scans.copies_folder()),
            count(self.scans.results_folder()),
        )
    }
}

// RG-277 : fermer et rouvrir. RG-286 : les tailles du disque.
#[test]
fn everything_is_back_after_reopening() {
    let mut bench = Bench::new();
    let id = bench.add("api.jar");
    bench.keep(id, VULNERABLE, Some("faux jar")).expect("kept");
    bench.scans.list().last_folder = Some("/dev".into());
    bench.scans.save().expect("saved");
    let before = bench.scans.list().clone();
    assert_eq!(bench.reopen(), Opening::Read);
    assert_eq!(*bench.scans.list(), before);
    assert_eq!(bench.copy(id), "faux jar");
    let report = bench.scans.read_report(id).expect("readable");
    assert_eq!(report.vulnerabilities.len(), 8);
    let entry = bench.entry(id);
    assert_eq!(entry.copy_bytes(), "faux jar".len() as u64);
    assert_eq!(entry.result_bytes(), VULNERABLE.len() as u64);
}

// RG-265 : la copie et le résultat remplacés. RG-266 : « Rescanner » ne remplace que le résultat.
#[test]
fn a_new_scan_replaces_the_old_files() {
    let bench = Bench::new();
    let id = bench.add("api.jar");
    bench.keep(id, VULNERABLE, Some("ancien")).expect("kept");
    bench.keep(id, CLEAN, Some("nouveau")).expect("kept");
    assert_eq!(bench.copy(id), "nouveau");
    assert_eq!(bench.entry(id).state(), State::Clean);
    assert_eq!(bench.files(), (1, 1));
    bench.keep(id, VULNERABLE, None).expect("kept");
    assert_eq!(bench.copy(id), "nouveau");
    assert!(matches!(bench.entry(id).state(), State::Found(_)));
    assert_eq!(bench.files(), (1, 1));
}

// RG-288 : la liste ne peut pas être enregistrée, l'ancien scan reste entier.
#[test]
fn a_failed_save_keeps_the_old_scan() {
    let mut bench = Bench::new();
    let id = bench.add("api.jar");
    bench.keep(id, CLEAN, Some("ancien")).expect("kept");
    let before = bench.entry(id);
    // Un dossier occupe la place du fichier temporaire.
    let blocked = bench.scans.folder.join(TEMPORARY_LIST);
    fs::create_dir(&blocked).expect("folder created");
    assert!(bench.keep(id, VULNERABLE, Some("nouveau")).is_err());
    assert!(bench.scans.is_failing());
    assert_eq!(bench.entry(id), before);
    assert_eq!(bench.copy(id), "ancien");
    assert_eq!(bench.files(), (1, 1));
    fs::remove_dir(&blocked).expect("removed");
    bench.scans.save().expect("saved");
    assert!(!bench.scans.is_failing());
    bench.reopen();
    assert_eq!(bench.entry(id), before);
}

// RG-278 : un résultat coupé, un autre abîmé sans changer de taille, et une copie absente.
#[test]
fn a_damaged_file_does_not_block_the_others() {
    let mut bench = Bench::new();
    let ids = ["a.jar", "b.jar", "c.jar"].map(|name| {
        let id = bench.add(name);
        bench.keep(id, CLEAN, Some("faux")).expect("kept");
        id
    });
    let path = |id| {
        let number = bench.entry(id).result.expect("a result").number;
        result_path(&bench.scans.folder, number)
    };
    let (cut, damaged) = (path(ids[0]), path(ids[1]));
    fs::write(cut, "{").expect("written");
    fs::write(damaged, "x".repeat(CLEAN.len())).expect("written");
    let copy = bench.scans.copy_of(&bench.entry(ids[1])).expect("a copy");
    fs::remove_file(copy).expect("removed");
    assert_eq!(bench.reopen(), Opening::Read);
    assert_eq!(bench.entry(ids[0]).state(), State::ToRescan);
    assert!(bench.entry(ids[0]).copy.is_some());
    // Vu seulement à la lecture.
    assert_eq!(bench.entry(ids[1]).state(), State::Clean);
    assert!(bench.scans.read_report(ids[1]).is_err());
    assert_eq!(bench.entry(ids[1]).state(), State::ToRescan);
    assert_eq!(bench.entry(ids[1]).copy, None);
    assert!(bench.scans.read_report(ids[2]).is_ok());
}

// Une liste illisible, ou d'une version future, est mise de côté sans être écrasée.
#[test]
fn an_unreadable_list_is_set_aside() {
    for text in ["{", r#"{"version":2,"next":1,"collapsed":[],"entries":[]}"#] {
        let mut bench = Bench::new();
        bench.scans.save().expect("saved");
        fs::write(bench.scans.folder.join(LIST), text).expect("written");
        assert_eq!(bench.reopen(), Opening::SetAside);
        assert!(bench.scans.list().entries().is_empty());
        let aside = fs::read_to_string(bench.scans.folder.join(INVALID_LIST));
        assert_eq!(aside.expect("set aside"), text);
    }
}

// RG-268, RG-287 : seul ce qui n'est plus dans la liste est supprimé.
#[test]
fn unlisted_files_are_removed() {
    let bench = Bench::new();
    let ids = ["a.jar", "b.jar"].map(|name| {
        let id = bench.add(name);
        bench.keep(id, CLEAN, Some(name)).expect("kept");
        id
    });
    bench.scans.list().remove(&ids[..1]);
    bench.scans.save_and_clean().expect("cleaned");
    assert_eq!(bench.files(), (1, 1));
    assert_eq!(bench.copy(ids[1]), "b.jar");
    // RG-287 : la copie seule.
    if let Some(entry) = bench.scans.list().get_mut(ids[1]) {
        entry.copy = None;
    }
    bench.scans.save_and_clean().expect("cleaned");
    assert_eq!(bench.files(), (0, 1));
}

// RG-639 : ce que Trivy a sauté n'est pas dans son rapport. Il reste connu, même sans la copie.
#[test]
fn a_skipped_part_is_kept_with_the_result() {
    let mut bench = Bench::new();
    let id = bench.add("requirements.txt");
    let skipped = Some(SkippedPart {
        reason: SkipReason::InexactVersions,
        libraries: 2,
    });
    bench.keep(id, CLEAN, Some("flask")).expect("kept");
    let mut entry = bench.entry(id);
    let result = entry.result.as_mut().expect("a result");
    result.summary.skipped = skipped;
    entry.copy = None;
    *bench.scans.list().get_mut(id).expect("a line") = entry;
    bench.scans.save().expect("saved");
    assert_eq!(bench.reopen(), Opening::Read);
    assert_eq!(bench.entry(id).state(), State::Incomplete);
    let report = bench.scans.read_report(id).expect("readable");
    assert_eq!(report.skipped, skipped);
}
