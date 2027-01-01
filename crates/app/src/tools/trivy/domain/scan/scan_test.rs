use std::{
    fs,
    sync::{
        Mutex,
        atomic::{AtomicU64, Ordering},
    },
    thread,
};

use super::{trivy_output::Received, *};
use crate::{
    core::worker::Worker,
    system::folder::LOGS,
    test_bench::logger,
    tools::trivy::{
        domain::settings::GIGABYTE,
        fake_trivy_test::{DAMAGED, DOWNLOAD, FakeTrivy, INSTALL_FAILED, NO_NETWORK, VULNERABLE},
    },
};

fn scanner(fake: &FakeTrivy, free_space: Arc<FreeSpace>) -> Scanner {
    let folder = fake.test.app_folder();
    Scanner {
        program: fake.program(),
        folders: fake.folders(),
        free_space,
        logger: logger(&folder),
        tool: "trivy",
    }
}

fn request(file: PathBuf) -> Request {
    Request {
        kind: FileKind::of(&file).expect("accepted file"),
        file,
        is_kept: false,
        uses_maven: false,
        dev_dependencies: true,
        base_updates: BaseUpdates::WithScan,
        preserved_space: 5 * GIGABYTE,
        progress: Arc::default(),
    }
}

fn lock_file(fake: &FakeTrivy) -> Request {
    request(fake.project_file("package-lock.json", "faux contenu"))
}

fn jar(fake: &FakeTrivy) -> Request {
    request(fake.project_file("api.jar", "faux jar"))
}

fn run(fake: &FakeTrivy, request: &Request) -> Outcome {
    let scanner = scanner(fake, Arc::new(|_| None));
    run_with(&scanner, request, &Cancel::default()).expect("not cancelled")
}

/// Un seul fichier, dont rien n'est gardé.
fn run_with(scanner: &Scanner, request: &Request, cancel: &Cancel) -> Result<Outcome, Cancelled> {
    let mut failed = FailedDownloads::default();
    scanner.run(request, &mut failed, &mut |_| Ok(()), cancel)
}

/// Ce qui doit rester après chaque scan, quelle que soit sa fin (RG-258).
const ONLY_BASES: [&str; 2] = ["db", "java-db"];

// RG-240 : c'est la copie qui est scannée, et l'original ne change pas.
#[test]
fn the_copy_is_scanned() {
    let fake = FakeTrivy::new();
    fake.answer("scan.json", VULNERABLE);
    let request = lock_file(&fake);
    let success = run(&fake, &request).expect("scanned");
    assert_eq!(success.report.vulnerabilities.len(), 8);
    assert!(success.old_bases.is_empty());
    assert_eq!(fake.noted("scanned"), "faux contenu");
    let original = fs::read_to_string(&request.file).expect("still there");
    assert_eq!(original, "faux contenu");
    let calls = fake.noted("calls");
    assert!(!calls.contains("projet"), "{calls}");
    assert_eq!(fake.left(), ONLY_BASES);
}

// RG-255 : Trivy annonce un succès pour un fichier abîmé.
#[test]
fn a_damaged_file_is_not_clean() {
    let fake = FakeTrivy::new();
    let healthy = run(&fake, &lock_file(&fake)).expect("scanned");
    assert!(healthy.report.is_analyzed);
    fake.answer("scan.json", DAMAGED);
    let damaged = run(&fake, &lock_file(&fake)).expect("scanned");
    assert!(!damaged.report.is_analyzed);
}

// RG-639 : Trivy n'a rien trouvé, mais il a sauté une ligne. Aussi en scannant la copie gardée.
#[test]
fn a_skipped_line_is_never_clean() {
    let fake = FakeTrivy::new();
    let file = fake.project_file("requirements.txt", "django==4.2\nflask>=2\n");
    let mut request = request(file);
    for is_kept in [false, true] {
        request.is_kept = is_kept;
        let success = run(&fake, &request).expect("scanned");
        let summary = success.report.summary();
        assert!(summary.is_incomplete());
        assert_eq!(summary.missing(), 1);
    }
}

// RG-252, RG-253 : une base absente est téléchargée, la base Java seulement pour un `.jar`.
#[test]
fn only_the_missing_bases_are_downloaded() {
    let fake = FakeTrivy::new();
    for base in Base::ALL {
        fake.uninstall(base);
    }
    run(&fake, &lock_file(&fake)).expect("scanned");
    assert_eq!(fake.steps(), ["db", "scan"]);
    run(&fake, &jar(&fake)).expect("scanned");
    assert_eq!(fake.steps(), ["db", "scan", "java-db", "scan"]);
    run(&fake, &jar(&fake)).expect("scanned");
    assert_eq!(fake.steps().len(), 5);
}

// RG-254 : mise à jour ratée, avec l'ancienne base puis sans aucune.
#[test]
fn a_failed_update_keeps_the_old_base() {
    let fake = FakeTrivy::new();
    fake.install(Base::Vulnerabilities, -2);
    fake.answer("db.err", NO_NETWORK);
    fake.answer("db.exit", "1");
    let success = run(&fake, &lock_file(&fake)).expect("scanned");
    let [old] = success.old_bases[..] else {
        panic!("one old base expected");
    };
    assert_eq!((old.base, old.has_failed), (Base::Vulnerabilities, true));
    fake.uninstall(Base::Vulnerabilities);
    let failure = Failure::NoBase(Base::Vulnerabilities);
    assert_eq!(run(&fake, &lock_file(&fake)), Err(failure));
    // RG-297 : tout est arrivé, ce n'est pas le réseau.
    fake.answer("db.err", INSTALL_FAILED);
    let failure = Failure::BaseNotInstalled(Base::Vulnerabilities);
    assert_eq!(run(&fake, &lock_file(&fake)), Err(failure));
    fake.answer("db.err", "write db: no space left on device\n");
    assert_eq!(run(&fake, &lock_file(&fake)), Err(Failure::DiskFull));
}

// RG-254, RG-290 : le réglage « Manuelle » garde une base périmée. Une base absente reste nécessaire.
#[test]
fn updates_by_hand_only_warn() {
    let fake = FakeTrivy::new();
    fake.install(Base::Java, -2);
    let mut request = jar(&fake);
    request.base_updates = BaseUpdates::ByHand;
    let success = run(&fake, &request).expect("scanned");
    let [old] = success.old_bases[..] else {
        panic!("one old base expected");
    };
    assert_eq!((old.base, old.has_failed), (Base::Java, false));
    assert_eq!(fake.steps(), ["scan"]);
    request.base_updates = BaseUpdates::WithScan;
    assert!(run(&fake, &request).expect("scanned").old_bases.is_empty());
    assert_eq!(fake.steps(), ["scan", "java-db", "scan"]);
}

// RG-283 : vu dans les messages seulement.
#[test]
fn an_unreachable_maven_repository_makes_the_result_incomplete() {
    let fake = FakeTrivy::new();
    let messages = include_str!("../../test_trivy/pom_no_maven.err");
    fake.answer("scan.err", messages);
    let pom = request(fake.project_file("pom.xml", "<project></project>"));
    let success = run(&fake, &pom).expect("scanned");
    assert_eq!(success.report.incomplete, 1);
}

// RG-285 : le choix arrive jusqu'à Trivy. RG-260 : ses variables n'y arrivent pas.
#[test]
fn trivy_receives_the_choices_and_nothing_else() {
    let fake = FakeTrivy::new();
    let mut pom = request(fake.project_file("pom.xml", "<project></project>"));
    run(&fake, &pom).expect("scanned");
    assert!(fake.noted("calls").contains("--offline-scan"));
    pom.uses_maven = true;
    run(&fake, &pom).expect("scanned");
    let calls = fake.noted("calls");
    let last = calls.lines().last().expect("a call");
    assert!(!last.contains("--offline-scan"), "{last}");
    let home = format!("HOME={}", fake.folders().home.display());
    let environment = fake.noted("env");
    assert!(
        environment.lines().any(|line| line == home),
        "{environment}"
    );
    assert!(!environment.contains("CARGO"), "{environment}");
}

// RG-291 : juste assez de place, puis un octet de moins. Rien n'est alors lancé.
#[test]
fn nothing_starts_without_enough_space() {
    let fake = FakeTrivy::new();
    let request = lock_file(&fake);
    let size = "faux contenu".len() as u64;
    let needed = 5 * GIGABYTE + 2 * size;
    let run = |free| {
        let scanner = scanner(&fake, Arc::new(move |_| Some(free)));
        run_with(&scanner, &request, &Cancel::default())
    };
    assert!(matches!(run(needed), Ok(Ok(_))));
    let free = needed - 1;
    let shortage = Failure::NotEnoughSpace(Shortage { free, needed });
    assert_eq!(run(free), Ok(Err(shortage)));
    assert_eq!(fake.steps(), ["scan"]);
}

// RG-291 : le disque se remplit entre deux téléchargements.
#[test]
fn the_space_is_checked_again_before_each_download() {
    let fake = FakeTrivy::new();
    for base in Base::ALL {
        fake.uninstall(base);
    }
    let checks = AtomicU64::new(0);
    let free_space = move |_: &Path| match checks.fetch_add(1, Ordering::Relaxed) {
        0 | 1 => Some(100 * GIGABYTE),
        _ => Some(6 * GIGABYTE),
    };
    let scanner = scanner(&fake, Arc::new(free_space));
    let outcome = run_with(&scanner, &jar(&fake), &Cancel::default());
    assert!(matches!(outcome, Ok(Err(Failure::NotEnoughSpace(_)))));
    assert_eq!(fake.steps(), ["db"]);
}

// RG-304 : raté une fois, le téléchargement n'est pas retenté dans la même série.
#[test]
fn a_failed_download_is_not_tried_again() {
    let fake = FakeTrivy::new();
    fake.answer("db.err", NO_NETWORK);
    fake.answer("db.exit", "1");
    let scanner = scanner(&fake, Arc::new(|_| None));
    let mut failed = FailedDownloads::default();
    let mut scan = || {
        let outcome = scanner.run(
            &lock_file(&fake),
            &mut failed,
            &mut |_| Ok(()),
            &Cancel::default(),
        );
        outcome.expect("not cancelled")
    };
    fake.install(Base::Vulnerabilities, -2);
    for _ in 0..2 {
        let success = scan().expect("scanned");
        assert!(success.old_bases[0].has_failed);
    }
    assert_eq!(fake.steps(), ["db", "scan", "scan"]);
    fake.uninstall(Base::Vulnerabilities);
    let failure = Failure::NoBase(Base::Vulnerabilities);
    assert_eq!(scan(), Err(failure));
    assert_eq!(fake.steps().len(), 3);
}

// RG-288 : un résultat qui ne peut pas être gardé est un échec.
#[test]
fn a_result_that_is_not_kept_is_a_failure() {
    let fake = FakeTrivy::new();
    let scanner = scanner(&fake, Arc::new(|_| None));
    let run = |kind: io::ErrorKind| {
        let mut failed = FailedDownloads::default();
        let mut keep = |_: &Staged<'_>| Err(kind.into());
        let request = lock_file(&fake);
        scanner.run(&request, &mut failed, &mut keep, &Cancel::default())
    };
    let full = run(io::ErrorKind::StorageFull);
    assert_eq!(full, Ok(Err(Failure::DiskFull)));
    let refused = run(io::ErrorKind::PermissionDenied);
    assert_eq!(refused, Ok(Err(Failure::CopyFailed)));
}

// RG-16 : chaque échec a sa raison.
#[test]
fn every_failure_has_its_reason() {
    let fake = FakeTrivy::new();
    let mut missing = lock_file(&fake);
    missing.file = fake.test.path().join("absent/package-lock.json");
    assert_eq!(run(&fake, &missing), Err(Failure::FileUnreadable));
    fake.answer("scan.json", "pas du JSON");
    assert_eq!(run(&fake, &lock_file(&fake)), Err(Failure::ScanFailed));
    fake.answer("scan.exit", "1");
    assert_eq!(run(&fake, &lock_file(&fake)), Err(Failure::ScanFailed));
    fs::remove_file(fake.program()).expect("removed");
    assert_eq!(run(&fake, &lock_file(&fake)), Err(Failure::TrivyNotStarted));
    assert_eq!(fake.left(), ONLY_BASES);
}

// RG-250 : l'étape et les Mo reçus pendant un téléchargement. RG-256, RG-258 : l'annulation arrête
// Trivy, garde l'autre base et ne laisse aucun reste.
#[test]
fn a_download_is_followed_then_cancelled() {
    let fake = FakeTrivy::new();
    fake.uninstall(Base::Vulnerabilities);
    let started = &DOWNLOAD[..DOWNLOAD.find("8.97 MiB").expect("a progress") + 90];
    fake.answer("db.err", started);
    fake.answer("db.wait", "");
    let scanner = scanner(&fake, Arc::new(|_| None));
    let ended = Arc::new(Mutex::new(None));
    let result = Arc::clone(&ended);
    let mut worker = Worker::new(move |request: Request, cancel: &Cancel| {
        let outcome = run_with(&scanner, &request, cancel);
        *result.lock().expect("not poisoned") = Some(outcome.is_err());
        outcome
    });
    let request = jar(&fake);
    let progress = Arc::clone(&request.progress);
    worker.submit(request, || {});
    fake.wait_for("db");
    let bytes = (8.97 * 1024.0 * 1024.0) as u64;
    let total = (149.44 * 1024.0 * 1024.0) as u64;
    let expected = Some(Received { bytes, total });
    for _ in 0..5000 {
        if progress.snapshot().received == expected {
            break;
        }
        thread::sleep(std::time::Duration::from_millis(1));
    }
    assert_eq!(progress.snapshot().received, expected);
    let stage = Stage::Downloading(Base::Vulnerabilities);
    assert_eq!(progress.snapshot().stage, stage);
    assert_eq!(progress.all_messages().lines().count(), 3);
    worker.finish();
    assert_eq!(*ended.lock().expect("not poisoned"), Some(true));
    assert_eq!(fake.left(), ["java-db"]);
    // RG-43, RG-251 : ni le fichier ni les messages dans le journal.
    let log = journal(&fake);
    assert!(log.contains("task cancelled tool=trivy"), "{log}");
    assert!(!log.contains("api.jar") && !log.contains("vulndb"), "{log}");
}

fn journal(fake: &FakeTrivy) -> String {
    let logs = fs::read_dir(fake.test.path().join(LOGS)).expect("a log");
    logs.map(|entry| fs::read_to_string(entry.expect("readable").path()).expect("text"))
        .collect()
}
