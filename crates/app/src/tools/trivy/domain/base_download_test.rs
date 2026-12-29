use super::*;
use crate::{
    core::{logger::Logger, settings::Settings, worker::Worker},
    tools::trivy::{
        domain::{disk_space::Shortage, settings::GIGABYTE},
        fake_trivy_test::{FakeTrivy, INSTALL_FAILED, NO_NETWORK},
    },
};

fn scanner(fake: &FakeTrivy, free: Option<u64>) -> Scanner {
    let folder = fake.test.app_folder();
    Scanner {
        program: fake.program(),
        folders: fake.folders(),
        free_space: Arc::new(move |_| free),
        logger: Arc::new(Logger::new(&folder, &Settings::default())),
        tool: "trivy",
    }
}

fn wanted(base: Base) -> BaseDownload {
    BaseDownload {
        base,
        preserved_space: 5 * GIGABYTE,
        progress: Arc::default(),
    }
}

fn run(fake: &FakeTrivy, base: Base) -> Result<(), Failure> {
    let result = scanner(fake, None).download_base(&wanted(base), &Cancel::default());
    result.expect("not cancelled")
}

fn metadata(fake: &FakeTrivy, base: Base) -> String {
    fs::read_to_string(fake.folders().metadata(base)).expect("a base")
}

fn content(fake: &FakeTrivy, base: Base) -> String {
    let file = fake.folders().base(base).join("trivy.db");
    fs::read_to_string(file).expect("a base")
}

// RG-316, RG-317 : valable, périmée ou absente, la base demandée est téléchargée, et elle seule.
#[test]
fn the_wanted_base_is_always_downloaded() {
    for state in [Some(24), Some(-2), None] {
        let fake = FakeTrivy::new();
        fake.uninstall(Base::Java);
        if let Some(next_update) = state {
            fake.install(Base::Java, next_update);
        }
        assert_eq!(run(&fake, Base::Java), Ok(()), "{state:?}");
        assert_eq!(fake.steps(), ["java-db"]);
        assert_eq!(content(&fake, Base::Java), "nouvelle base\n");
        assert!(!metadata(&fake, Base::Java).contains(LONG_AGO));
        assert_eq!(fake.left(), ["db", "java-db"]);
    }
}

// RG-316 : c'est ce qui oblige le vrai Trivy à remplacer une base valable.
#[test]
fn a_valid_base_looks_outdated_during_the_download() {
    let fake = FakeTrivy::new();
    let base = Base::Vulnerabilities;
    let before = metadata(&fake, base);
    fs::create_dir_all(&fake.folders().temporary).expect("folder created");
    let outdated = Outdated::mark(&fake.folders(), base).expect("written");
    let installed = bases::read(&fake.folders(), base).expect("still usable");
    assert!(installed.can_be_updated(chrono::Utc::now()));
    // Sa date affichée ne change pas, ni sa version.
    let changed: Value = serde_json::from_str(&metadata(&fake, base)).expect("valid");
    let original: Value = serde_json::from_str(&before).expect("valid");
    for kept in ["Version", "UpdatedAt"] {
        assert_eq!(changed[kept], original[kept]);
    }
    drop(outdated);
    assert_eq!(metadata(&fake, base), before);
}

// RG-316 : après un échec, l'ancienne base est là, avec ses dates.
#[test]
fn a_failure_keeps_the_old_base_and_its_dates() {
    let base = Base::Vulnerabilities;
    for (error, failure) in [
        (NO_NETWORK, Failure::NoBase(base)),
        (INSTALL_FAILED, Failure::BaseNotInstalled(base)),
        ("no space left on device\n", Failure::DiskFull),
    ] {
        let fake = FakeTrivy::new();
        let before = metadata(&fake, base);
        fake.answer("db.err", error);
        fake.answer("db.exit", "1");
        assert_eq!(run(&fake, base), Err(failure));
        assert_eq!(metadata(&fake, base), before);
        assert_eq!(content(&fake, base), "fausse base");
    }
}

// Un succès annoncé sans rien télécharger n'en est pas un.
#[test]
fn a_success_without_a_new_base_is_a_failure() {
    let fake = FakeTrivy::new();
    let before = metadata(&fake, Base::Java);
    fake.answer("java-db.exit", "0");
    assert_eq!(run(&fake, Base::Java), Err(Failure::NoBase(Base::Java)));
    assert_eq!(metadata(&fake, Base::Java), before);
}

// RG-316, RG-318 : annulé pendant le téléchargement.
#[test]
fn a_cancelled_download_keeps_the_old_base() {
    let fake = FakeTrivy::new();
    let base = Base::Vulnerabilities;
    let before = metadata(&fake, base);
    fake.answer("db.wait", "");
    let scanner = scanner(&fake, None);
    let mut worker =
        Worker::new(move |base, cancel: &_| scanner.download_base(&wanted(base), cancel));
    worker.submit(base, || {});
    fake.wait_for("db");
    assert_ne!(metadata(&fake, base), before);
    worker.finish();
    assert_eq!(metadata(&fake, base), before);
    assert_eq!(fake.left(), ["db", "java-db"]);
}

// RG-291 : la place est contrôlée avant de toucher à quoi que ce soit.
#[test]
fn a_lack_of_space_stops_everything() {
    let fake = FakeTrivy::new();
    let before = metadata(&fake, Base::Java);
    let free = 6 * GIGABYTE;
    let result = scanner(&fake, Some(free)).download_base(&wanted(Base::Java), &Cancel::default());
    let failure = result
        .expect("not cancelled")
        .expect_err("not enough space");
    assert!(matches!(
        failure,
        Failure::NotEnoughSpace(Shortage {
            free: 6_442_450_944,
            ..
        })
    ));
    assert!(fake.steps().is_empty());
    assert_eq!(metadata(&fake, Base::Java), before);
}
