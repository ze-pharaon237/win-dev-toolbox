use std::{
    fs,
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
    time::Duration,
};

use super::*;
use crate::{
    core::{logger::Logger, settings::Settings, worker::Worker},
    tools::trivy::{
        domain::{
            scan_list::{Entry, State},
            settings::GIGABYTE,
        },
        fake_trivy_test::{CLEAN, FakeTrivy, VULNERABLE},
    },
};

struct Bench {
    fake: FakeTrivy,
    scans: Arc<KeptScans>,
}

impl Bench {
    fn new() -> Self {
        let fake = FakeTrivy::new();
        let folder = fake.test.path().join("session/trivy");
        let scans = Arc::new(KeptScans::open(folder).0);
        Self { fake, scans }
    }

    fn scanner(
        &self,
        free_space: impl Fn(&Path) -> Option<u64> + Send + Sync + 'static,
    ) -> Scanner {
        let folder = self.fake.test.app_folder();
        Scanner {
            program: self.fake.program(),
            folders: self.fake.folders(),
            free_space: Arc::new(free_space),
            logger: Arc::new(Logger::new(&folder, &Settings::default())),
            tool: "trivy",
        }
    }

    fn add(&self, name: &str) -> Item {
        let file = self.fake.project_file(name, name);
        let kind = FileKind::of(&file).expect("accepted file");
        let id = self.scans.list().find_or_add(&file, kind, "latest");
        Item {
            id,
            kind,
            kept_copy: None,
        }
    }

    fn series(&self, items: &[Item]) -> Series {
        Series {
            items: items.to_vec(),
            uses_maven: false,
            settings: TrivySettings::default(),
            scans: Arc::clone(&self.scans),
            live: Arc::default(),
        }
    }

    fn run(&self, items: &[Item]) -> SeriesEnd {
        let scanner = self.scanner(|_| None);
        run(&scanner, &self.series(items), &Cancel::default()).expect("not cancelled")
    }

    fn entry(&self, item: &Item) -> Entry {
        self.scans.list().get(item.id).expect("a line").clone()
    }

    fn state(&self, item: &Item) -> State {
        self.entry(item).state()
    }
}

// RG-249 : un échec au milieu n'arrête pas la série.
#[test]
fn a_failure_does_not_stop_the_series() {
    let bench = Bench::new();
    let items = ["a.jar", "b.jar", "c.jar"].map(|name| bench.add(name));
    let missing = bench.entry(&items[1]).file;
    fs::remove_file(missing).expect("removed");
    let end = bench.run(&items);
    assert_eq!(end.failures, [(items[1].id, Failure::FileUnreadable)]);
    assert_eq!(bench.state(&items[0]), State::Clean);
    assert_eq!(bench.state(&items[2]), State::Clean);
    let problem = Problem::Failed(Failure::FileUnreadable);
    assert_eq!(bench.state(&items[1]), State::NoResult(problem));
    assert_eq!(bench.fake.steps(), ["scan", "scan"]);
    // Jamais deux Trivy en même temps.
    assert_eq!(bench.fake.noted("overlaps"), "");
}

// RG-266, RG-267, RG-288 : l'original change, puis disparaît.
#[test]
fn rescanning_uses_the_copy_and_updating_the_original() {
    let bench = Bench::new();
    let item = bench.add("api.jar");
    bench.run(std::slice::from_ref(&item));
    let original = bench.entry(&item).file;
    fs::write(&original, "nouveau").expect("written");

    let rescan = Item {
        kept_copy: bench.scans.copy_of(&bench.entry(&item)),
        ..item.clone()
    };
    bench.run(std::slice::from_ref(&rescan));
    assert_eq!(bench.fake.noted("scanned"), "api.jar");
    bench.run(std::slice::from_ref(&item));
    assert_eq!(bench.fake.noted("scanned"), "nouveau");

    fs::remove_file(&original).expect("removed");
    let before = bench.entry(&item);
    let end = bench.run(std::slice::from_ref(&item));
    assert_eq!(end.failures.len(), 1);
    let after = bench.entry(&item);
    assert_eq!((&after.copy, &after.result), (&before.copy, &before.result));
    let rescan = Item {
        kept_copy: bench.scans.copy_of(&after),
        ..item.clone()
    };
    assert_eq!(bench.run(&[rescan]), SeriesEnd::default());
    assert_eq!(bench.fake.noted("scanned"), "nouveau");
}

// RG-256 : annulée au deuxième fichier sur trois, qui garde son ancien résultat.
#[test]
fn a_cancelled_series_keeps_what_it_has() {
    let bench = Bench::new();
    let items = ["a.jar", "b.jar", "c.jar"].map(|name| bench.add(name));
    bench.fake.answer("scan.json", VULNERABLE);
    bench.run(&items[1..2]);
    let before = bench.entry(&items[1]);
    bench.fake.answer("scan.json", CLEAN);
    bench.fake.forget("calls");

    // La place libre est demandée une fois par fichier : au deuxième, Trivy ne rend plus la main.
    let checks = AtomicU64::new(0);
    let wait = bench.fake.test.path().join("fake/scan.wait");
    let scanner = bench.scanner(move |_| {
        if checks.fetch_add(1, Ordering::Relaxed) == 1 {
            fs::write(&wait, "").expect("written");
        }
        None
    });
    let mut worker = Worker::new(move |series: Series, cancel: &_| run(&scanner, &series, cancel));
    worker.submit(bench.series(&items), || {});
    for _ in 0..5000 {
        if bench.fake.steps().len() == 2 {
            break;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    worker.finish();
    assert_eq!(bench.fake.steps().len(), 2);
    assert_eq!(bench.state(&items[0]), State::Clean);
    assert_eq!(bench.entry(&items[1]), before);
    assert_eq!(bench.entry(&items[2]).result, None);
}

// RG-291, RG-292 : la place manque au milieu de la série. Les suivants ne sont pas scannés.
#[test]
fn the_series_stops_when_the_disk_is_filling() {
    let bench = Bench::new();
    let items = ["a.jar", "b.jar", "c.jar"].map(|name| bench.add(name));
    let checks = AtomicU64::new(0);
    let scanner = bench.scanner(move |_| match checks.fetch_add(1, Ordering::Relaxed) {
        0 => Some(100 * GIGABYTE),
        _ => Some(GIGABYTE),
    });
    let series = bench.series(&items);
    let end = run(&scanner, &series, &Cancel::default()).expect("not cancelled");
    assert_eq!(end.failures.len(), 1);
    assert_eq!(bench.state(&items[0]), State::Clean);
    for item in &items[1..] {
        let state = bench.state(item);
        assert!(matches!(
            state,
            State::NoResult(Problem::Failed(Failure::NotEnoughSpace(_)))
        ));
    }
    assert_eq!(bench.fake.steps(), ["scan"]);
}
