use super::*;
use crate::system::folder::folder_test::TestFolder;

/// Écrit une fausse base, comme Trivy. `next_update` : dans combien d'heures elle sera périmée.
pub fn install(folders: &Folders, base: Base, next_update: i64) {
    let folder = folders.base(base);
    fs::create_dir_all(&folder).expect("folder created");
    fs::write(folder.join("trivy.db"), "fausse base").expect("base written");
    let time = |hours| (Utc::now() + TimeDelta::hours(hours)).to_rfc3339();
    let metadata = format!(
        "{{\"Version\":2,\"NextUpdate\":\"{}\",\"UpdatedAt\":\"{}\",\"DownloadedAt\":\"{}\"}}",
        time(next_update),
        time(next_update - 24),
        time(next_update - 23),
    );
    fs::write(folder.join(METADATA), metadata).expect("metadata written");
}

fn folders(test: &TestFolder) -> Folders {
    Folders::new(test.path().join("trivy"))
}

// Le vrai fichier de Trivy 0.77.0, avec ses neuf chiffres après la virgule.
#[test]
fn the_real_metadata_is_read() {
    let test = TestFolder::new();
    let folders = folders(&test);
    install(&folders, Base::Vulnerabilities, 1);
    let real = include_str!("../test_trivy/metadata.json");
    let path = folders.base(Base::Vulnerabilities).join(METADATA);
    fs::write(path, real).expect("metadata written");
    let base = read(&folders, Base::Vulnerabilities).expect("installed");
    let day = base.updated_at.format("%Y-%m-%d").to_string();
    assert_eq!(day, "2026-12-29");
    // RG-286 : la taille du disque.
    assert_eq!(base.bytes, ("fausse base".len() + real.len()) as u64);
}

// RG-254 : périmée, puis périmée mais prise il y a moins d'une heure.
#[test]
fn an_outdated_base_is_recognized() {
    let now = Utc::now();
    let base = |next_update, downloaded_at| Installed {
        updated_at: now,
        next_update: now + TimeDelta::minutes(next_update),
        downloaded_at: now - TimeDelta::minutes(downloaded_at),
        bytes: 0,
    };
    let state = |base: Installed| (base.is_outdated(now), base.can_be_updated(now));
    assert_eq!(state(base(1, 600)), (false, false));
    assert_eq!(state(base(-1, 600)), (true, true));
    assert_eq!(state(base(-1, 30)), (true, false));
}

// RG-258 : une base sans `metadata.json` est un reste. Une base entière est gardée.
#[test]
fn only_leftovers_are_removed() {
    let test = TestFolder::new();
    let folders = folders(&test);
    install(&folders, Base::Java, 1);
    install(&folders, Base::Vulnerabilities, 1);
    let unfinished = folders.base(Base::Vulnerabilities);
    fs::remove_file(unfinished.join(METADATA)).expect("removed");
    assert_eq!(read(&folders, Base::Vulnerabilities), None);
    for folder in [&folders.temporary, &folders.scan, &folders.home] {
        fs::create_dir_all(folder.join("reste")).expect("folder created");
    }
    folders.remove_leftovers();
    let left = fs::read_dir(&folders.cache).expect("readable").count();
    assert_eq!(left, 1);
    assert!(read(&folders, Base::Java).is_some());
}

// RG-287
#[test]
fn a_removed_base_is_absent() {
    let test = TestFolder::new();
    let folders = folders(&test);
    install(&folders, Base::Java, 1);
    remove(&folders, Base::Java).expect("removed");
    assert_eq!(read(&folders, Base::Java), None);
    assert!(!folders.base(Base::Java).exists());
}

// RG-252
#[test]
fn only_a_jar_needs_the_java_base() {
    for kind in [FileKind::PackageLock, FileKind::GradleLock, FileKind::Pom] {
        assert_eq!(Base::needed_for(kind), [Base::Vulnerabilities]);
    }
    assert_eq!(Base::needed_for(FileKind::Jar), Base::ALL);
}
