use std::sync::Arc;

use super::*;
use crate::{
    test_bench::TestFolder,
    tools::ansible_vault::domain::{linked::Secret, vault::reading::Content},
};

const TEXT: &str = "faux-contenu-repere";
const PASSWORD: &str = "faux-mot-de-passe";

fn content() -> PageContent {
    PageContent {
        encrypted: TEXT.to_owned(),
        saved: Some(Arc::new(Secret {
            content: Content::Text(TEXT.to_owned()),
            password: PASSWORD.to_owned(),
        })),
        ..PageContent::default()
    }
}

fn file(root: &Path) -> PathBuf {
    root.join(".cache/ansible-vault/page.cache")
}

fn is_the_same(page: &AwayPage) -> bool {
    let content = page.take().expect("back").expect("not lost");
    let saved = content.saved.expect("a secret");
    content.encrypted == TEXT && saved.password == PASSWORD
}

// RG-210, RG-212 : écrit, relu, puis supprimé. Ni le texte ni le mot de passe n'y sont lisibles.
#[test]
fn the_content_goes_to_the_disk_and_back() {
    let folder = TestFolder::new();
    let cache = PageCache::new(Some(folder.path()));
    let page = AwayPage::new(content());
    page.store(&cache);
    assert!(page.take().is_none());
    assert!(matches!(&page.lock().place, Place::Disk(passwords) if *passwords == [PASSWORD]));
    let bytes = fs::read(file(folder.path())).expect("a cache");
    for text in [TEXT, PASSWORD, "encrypted"] {
        let mut parts = bytes.windows(text.len());
        assert!(!parts.any(|part| part == text.as_bytes()), "{text}");
    }
    page.restore(&cache);
    assert!(!folder.path().join(".cache/ansible-vault").exists());
    assert!(is_the_same(&page));
    // Déjà repris : une tâche en retard ne ramène rien.
    page.store(&cache);
    page.restore(&cache);
    assert!(page.take().is_some_and(|content| content.is_none()));
}

// RG-211, RG-212 : après un arrêt brutal, le cache est illisible, puis supprimé au lancement.
#[test]
fn a_crash_leaves_nothing_readable() {
    let folder = TestFolder::new();
    let first = PageCache::new(Some(folder.path()));
    first.write(TEXT.into()).expect("written");
    let bytes = fs::read(file(folder.path())).expect("a cache");
    let second = PageCache::new(Some(folder.path()));
    assert!(!file(folder.path()).exists());
    second.write(Vec::new()).expect("written");
    fs::write(file(folder.path()), &bytes).expect("the old cache");
    assert_eq!(first.read().as_deref(), Some(TEXT.as_bytes()));
    assert_eq!(second.read(), None);
    // Avec la même clé, deux écritures du même contenu sont différentes.
    first.write(TEXT.into()).expect("written");
    assert_ne!(fs::read(file(folder.path())).expect("a cache"), bytes);
}

// RG-213 : disque plein ou dossier non modifiable, le contenu reste en mémoire.
#[test]
fn a_failed_write_loses_nothing() {
    let folder = TestFolder::new();
    let full = PageCache::new(Some(folder.path()));
    // Un dossier à la place du fichier : l'écriture échoue.
    fs::create_dir_all(folder.path().join(".cache/ansible-vault/writing.tmp")).expect("blocker");
    for cache in [full, PageCache::new(None)] {
        let page = AwayPage::new(content());
        page.store(&cache);
        assert!(matches!(page.lock().place, Place::Memory(_)));
        page.restore(&cache);
        assert!(is_the_same(&page));
    }
}

// RG-213 : abîmé, coupé ou supprimé, le contenu est perdu, et rien d'autre n'est affiché.
#[test]
fn a_damaged_cache_is_noticed() {
    let folder = TestFolder::new();
    let cache = PageCache::new(Some(folder.path()));
    let path = file(folder.path());
    for damage in [
        &(|bytes: &mut Vec<u8>| bytes[0] ^= 1) as &dyn Fn(&mut Vec<u8>),
        &|bytes| bytes[20] ^= 1,
        &|bytes| bytes.truncate(40),
        &Vec::clear,
    ] {
        let page = AwayPage::new(content());
        page.store(&cache);
        let mut bytes = fs::read(&path).expect("a cache");
        damage(&mut bytes);
        fs::write(&path, bytes).expect("damaged");
        page.restore(&cache);
        assert!(page.take().is_some_and(|content| content.is_none()));
    }
    let page = AwayPage::new(content());
    page.store(&cache);
    fs::remove_file(&path).expect("removed");
    page.restore(&cache);
    assert!(page.take().is_some_and(|content| content.is_none()));
}
