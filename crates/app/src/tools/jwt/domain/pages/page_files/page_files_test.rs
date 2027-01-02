use super::*;
use crate::test_bench::TestFolder;

fn page(name: &str, token: &str) -> Page {
    let mut page = Page::new(name.to_owned());
    token.clone_into(&mut page.draft.token);
    page.summary.has_text = !token.is_empty();
    page
}

fn names(folder: &TestFolder, inside: &str) -> Vec<String> {
    let entries = fs::read_dir(folder.path().join(inside));
    let mut names: Vec<String> = entries
        .into_iter()
        .flatten()
        .map(|entry| entry.expect("readable entry").file_name())
        .map(|name| name.to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// Trois pages enregistrées, dont la deuxième est gardée. La troisième est affichée.
fn three_pages(files: &PageFiles, is_closed: bool) -> PageList {
    let mut list = PageList::default();
    for number in 1..=3 {
        let page = page(&format!("Token {number}"), &format!("fake.{number}"));
        let id = list.add(&page, None);
        files.write(id, number == 2, &page).expect("written page");
    }
    list.current = 3;
    list.is_closed = is_closed;
    files.write_index(&list).expect("written index");
    list
}

// RG-131 : le dossier et l'extension disent si la page est gardée. Son nom n'est nulle part.
#[test]
fn a_page_is_in_one_folder_only() {
    let folder = TestFolder::new();
    let files = PageFiles::new(folder.path());
    let page = page("Mon client", "fake.token");
    files.write(7, false, &page).expect("written page");
    assert_eq!(names(&folder, ".cache/jwt"), ["7.cache"]);
    assert!(files.read(7).ok().as_ref() == Some(&page));

    files.write(7, true, &page).expect("written page");
    assert!(names(&folder, ".cache/jwt").is_empty());
    assert_eq!(names(&folder, "session/jwt"), ["7.json"]);
    assert!(files.read(7).ok().as_ref() == Some(&page));

    files.delete(7).expect("deleted page");
    assert!(names(&folder, "session/jwt").is_empty());
    assert_eq!(files.read(7).err(), Some(ReadError::Missing));
    // Supprimer deux fois n'est pas une erreur.
    files.delete(7).expect("nothing to delete");
}

// RG-134 : à la fermeture, une page à garder change de dossier. Le refaire ne casse rien.
#[test]
fn keeping_a_page_moves_it() {
    let folder = TestFolder::new();
    let files = PageFiles::new(folder.path());
    let page = page("Token 1", "fake.token");
    files.write(1, false, &page).expect("written page");
    for _ in 0..2 {
        files.keep(1).expect("kept page");
        assert_eq!(names(&folder, "session/jwt"), ["1.json"]);
        assert!(names(&folder, ".cache/jwt").is_empty());
    }
    assert!(files.read(1).ok() == Some(page));
}

// RG-141 : avec l'index, aucune page n'est ouverte. Ici elles sont illisibles, et personne ne le voit.
#[test]
fn the_index_is_enough_to_list_the_pages() {
    let folder = TestFolder::new();
    let files = PageFiles::new(folder.path());
    let list = three_pages(&files, true);
    for path in [
        files.path(1, false),
        files.path(2, true),
        files.path(3, false),
    ] {
        fs::write(path, "not a page").expect("damaged page");
    }
    let opening = files.open();
    assert_eq!(opening.set_aside, 0);
    assert!(!opening.is_restored);
    assert_eq!(opening.list.ids(), list.ids());
    assert_eq!(opening.list.current, 3);
    let is_kept: Vec<bool> = opening.list.iter().map(|entry| entry.is_kept).collect();
    assert_eq!(is_kept, [false, true, false]);
}

// RG-136 : index absent, puis abîmé. La liste est refaite à partir des fichiers.
#[test]
fn a_lost_index_is_rebuilt() {
    let folder = TestFolder::new();
    let files = PageFiles::new(folder.path());
    let list = three_pages(&files, true);
    let index = files.cache.join(INDEX);
    for damage in [None, Some("{\"entries\":")] {
        match damage {
            None => fs::remove_file(&index).expect("removed index"),
            Some(text) => fs::write(&index, text).expect("damaged index"),
        }
        let opening = files.open();
        assert_eq!(opening.set_aside, 0);
        assert_eq!(opening.list.ids(), list.ids());
        let names: Vec<&str> = opening.list.iter().map(|it| it.name.as_str()).collect();
        assert_eq!(names, ["Token 1", "Token 2", "Token 3"]);
        assert_eq!(opening.list.current, 1);
        files.write_index(&opening.list).expect("written index");
    }
}

// RG-136 : supprimer `.cache/` ne perd que les pages pas encore gardées.
#[test]
fn without_the_cache_the_kept_pages_remain() {
    let folder = TestFolder::new();
    let files = PageFiles::new(folder.path());
    three_pages(&files, false);
    fs::remove_dir_all(folder.path().join(CACHE)).expect("removed cache");
    let mut opening = files.open();
    assert_eq!(opening.list.ids(), [2]);
    // Rien ne dit que l'appli s'est mal fermée.
    assert!(!opening.is_restored);
    // Un numéro déjà pris n'est jamais redonné.
    assert_eq!(opening.list.add(&page("", ""), None), 3);
}

// RG-134 : sans fermeture normale, la session est annoncée, sauf si elle est vide.
#[test]
fn an_interrupted_session_is_announced() {
    let folder = TestFolder::new();
    let files = PageFiles::new(folder.path());
    assert!(!files.open().is_restored);
    three_pages(&files, false);
    assert!(files.open().is_restored);
    fs::remove_file(files.cache.join(INDEX)).expect("removed index");
    assert!(files.open().is_restored);

    let folder = TestFolder::new();
    let files = PageFiles::new(folder.path());
    let blank = page("Token 1", "");
    let mut list = PageList::default();
    let id = list.add(&blank, None);
    files.write(id, false, &blank).expect("written page");
    files.write_index(&list).expect("written index");
    assert!(!files.open().is_restored);
}

// RG-124 : mise de côté, jamais écrasée, même deux fois. Les autres pages s'ouvrent.
#[test]
fn an_unreadable_page_is_set_aside() {
    let folder = TestFolder::new();
    let files = PageFiles::new(folder.path());
    three_pages(&files, true);
    for text in ["first", "second"] {
        fs::write(files.path(1, false), text).expect("damaged page");
        assert_eq!(files.read(1).err(), Some(ReadError::Unreadable));
    }
    assert_eq!(
        names(&folder, ".cache/jwt"),
        ["1.invalid-2.cache", "1.invalid.cache", "3.cache", INDEX]
    );
    let kept = fs::read_to_string(files.cache.join("1.invalid.cache"));
    assert_eq!(kept.expect("readable file"), "first");
    assert!(files.read(2).is_ok());

    // Sans index non plus, les pages mises de côté ne reviennent pas.
    fs::write(files.path(3, false), [0xFF, 0x00]).expect("damaged page");
    fs::remove_file(files.cache.join(INDEX)).expect("removed index");
    let opening = files.open();
    assert_eq!(opening.set_aside, 1);
    assert_eq!(opening.list.ids(), [2]);
}

// RG-124 : une écriture interrompue laisse la version précédente entière.
#[test]
fn a_failed_write_keeps_the_previous_version() {
    let folder = TestFolder::new();
    let files = PageFiles::new(folder.path());
    let first = page("Token 1", "fake.first");
    files.write(1, true, &first).expect("written page");
    // Un dossier à la place du fichier provisoire : rien ne peut plus s'écrire.
    fs::create_dir_all(files.cache.join(TEMPORARY)).expect("blocked file");
    assert!(
        files
            .write(1, true, &page("Token 1", "fake.second"))
            .is_err()
    );
    assert!(files.read(1).ok() == Some(first));
}

// F-102 : l'index reste dans `.cache/`, qui n'est pas sauvegardé. La page gardée suffit à tout retrouver.
#[test]
fn a_kept_page_is_complete_without_the_index() {
    let (folder, other) = (TestFolder::new(), TestFolder::new());
    let mut list = three_pages(&PageFiles::new(folder.path()), true);
    let before = list.get_mut(2).expect("a page").clone();
    let to = other.path().join("session/jwt");
    fs::create_dir_all(&to).expect("created");
    let from = folder.path().join("session/jwt/2.json");
    fs::copy(from, to.join("2.json")).expect("copied");
    let mut opening = PageFiles::new(other.path()).open();
    assert!(!opening.is_restored && opening.set_aside == 0);
    let after = opening.list.get_mut(2).expect("a page").clone();
    assert!(after.is_kept && after.name == before.name);
    assert!(after.is_pinned == before.is_pinned && after.summary == before.summary);
}
