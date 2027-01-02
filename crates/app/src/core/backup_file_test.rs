use std::fs;

use super::*;
use crate::{core::worker::cancelled, test_bench::TestFolder};

const MARKER: &str = "faux-texte-repere";

fn version(text: &str) -> Version {
    text.parse().expect("a version")
}

fn about() -> About {
    let date = NaiveDateTime::parse_from_str("2027-01-02 17:45:03", DATE_FORMAT);
    About {
        app: version("0.44.0"),
        date: date.expect("a date"),
    }
}

fn secret(text: &str) -> Secret {
    let mut secret = Secret::default();
    secret.push(text);
    secret
}

fn entry(name: &str, size: usize, is_sealed: bool) -> Entry {
    Entry {
        name: name.to_owned(),
        modified: UNIX_EPOCH + Duration::new(1_800_000_000, 123_456_700),
        size: size as u64,
        is_sealed,
    }
}

/// Deux fichiers, dont un plus long qu'un morceau.
fn files() -> Vec<(Entry, Vec<u8>)> {
    let long = MARKER.repeat(BLOCK / 4).into_bytes();
    vec![
        (entry("session/notes/1.ngbmd", long.len(), false), long),
        (entry("session/vide é", 0, true), Vec::new()),
    ]
}

fn write(password: Option<&Secret>) -> Vec<u8> {
    let mut writer = Writer::new(Vec::new(), about(), 7, password).expect("a header");
    for (entry, content) in files() {
        let (cancel, progress) = (Cancel::default(), Progress::default());
        let added = writer.add(&entry, &mut &*content, &cancel, &progress);
        assert_eq!(added, Ok(()));
    }
    writer.finish().expect("written")
}

/// Le nombre de notes, puis chaque fichier avec son contenu.
type Everything = (u32, Vec<(Entry, Vec<u8>)>);

fn read(bytes: &[u8], password: Option<&Secret>) -> Result<Everything, Stop> {
    let folder = TestFolder::new();
    let path = folder.path().join("a.ngbbackup");
    fs::write(&path, bytes).expect("written");
    let mut backup = Backup::open(&path, version("0.44.0"))?;
    let (cancel, progress) = (Cancel::default(), Progress::default());
    let (notes, mut contents) = backup.read(password, &cancel, &progress)?;
    let mut found = Vec::new();
    while let Some(entry) = contents.next_entry()? {
        let mut content = Vec::new();
        contents.copy(entry.size, &mut content, &cancel, &progress)?;
        found.push((entry, content));
    }
    contents.finish()?;
    Ok((notes, found))
}

// F-101, RG-769 : ce qui est écrit se relit, avec et sans mot de passe.
#[test]
fn a_backup_gives_everything_back() {
    assert_eq!(read(&write(None), None), Ok((7, files())));
    let password = secret("faux mot de passe");
    let bytes = write(Some(&password));
    assert_eq!(read(&bytes, Some(&password)), Ok((7, files())));
    // Ni le contenu, ni les noms, ne se lisent.
    let is_found = |text: &str| {
        bytes
            .windows(text.len())
            .any(|part| part == text.as_bytes())
    };
    assert!(!is_found(MARKER) && !is_found("session"));
    // Le même contenu, avec le même mot de passe, n'a jamais la même clé.
    assert_ne!(bytes, write(Some(&password)));
}

// RG-773
#[test]
fn a_wrong_password_is_told() {
    let bytes = write(Some(&secret("le bon")));
    for password in [None, Some(&secret("le mauvais")), Some(&secret(""))] {
        let refused = Err(Failure::WrongPassword.into());
        assert_eq!(read(&bytes, password), refused);
    }
}

// RG-773 : chaque octet compte. Un seul changé, ou un fichier coupé, et rien n'est lu.
#[test]
fn a_damaged_backup_is_refused() {
    let password = secret("faux");
    for password in [None, Some(&password)] {
        let bytes = write(password);
        let header = bytes
            .windows(4)
            .position(|part| part == b"---\n")
            .expect("a header")
            + 4;
        let body = header + if password.is_some() { TAG_SIZE } else { 0 };
        let places = [
            body,
            body + 5,
            bytes.len() / 2,
            bytes.len() - 40,
            bytes.len() - 1,
        ];
        for place in places {
            let mut changed = bytes.clone();
            changed[place] ^= 1;
            let refused = Err(Failure::Damaged.into());
            assert_eq!(read(&changed, password), refused, "{place}");
        }
        for length in [body, body + 10, bytes.len() - TAG_SIZE, bytes.len() - 1] {
            let refused = Err(Failure::Damaged.into());
            assert_eq!(read(&bytes[..length], password), refused, "{length}");
        }
    }
}

// RG-773 : la raison dit ce qui ne va pas.
#[test]
fn another_file_or_a_newer_one_is_refused() {
    let bytes = write(None);
    let changed = |from: &str, to: &str| {
        let text = String::from_utf8_lossy(&bytes[..200]).replacen(from, to, 1);
        read(text.as_bytes(), None)
    };
    let refused = |failure: Failure| Err(failure.into());
    assert_eq!(read(b"", None), refused(Failure::NotABackup));
    assert_eq!(read(b"PK\x03\x04", None), refused(Failure::NotABackup));
    let newer = changed("backup: 1", "backup: 2");
    assert_eq!(newer, refused(Failure::Newer));
    assert_eq!(changed("0.44.0", "0.45.0"), refused(Failure::Newer));
    assert_eq!(changed("0.44.0", "abc"), refused(Failure::Damaged));
    let rounds = format!("salt: AAAA\nrounds: {}\n---", u32::MAX);
    assert_eq!(changed("---", &rounds), refused(Failure::Damaged));
}

// RG-772 : annulé entre deux morceaux.
#[test]
fn a_cancelled_work_stops() {
    let mut writer = Writer::new(Vec::new(), about(), 0, None).expect("a header");
    let (entry, content) = files().swap_remove(0);
    let stopped = writer.add(&entry, &mut &*content, &cancelled(), &Progress::default());
    assert_eq!(stopped, Err(Stop::Cancelled));
}
