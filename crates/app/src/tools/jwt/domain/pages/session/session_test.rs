use std::fs;

use super::*;
use crate::{
    system::folder::{CACHE, SESSION},
    test_bench::TestFolder,
    tools::jwt::domain::{analysis, signing::secret::Encoding},
};

const KEY: &str = "fake-marker-key";

struct Bench {
    folder: TestFolder,
    worker: Calculator,
    session: Session,
}

impl Bench {
    fn new() -> Self {
        let folder = TestFolder::new();
        let session = Session::new(Some(folder.path()));
        let mut bench = Self {
            folder,
            worker: Worker::new(analysis::run),
            session,
        };
        bench.session.open_now(&mut bench.worker, false);
        bench
    }

    /// L'appli relancée. Sans `close`, comme après un arrêt brutal.
    fn restart(&mut self) {
        self.flush();
        self.session = Session::new(Some(self.folder.path()));
        self.session.open_now(&mut self.worker, false);
    }

    fn flush(&mut self) {
        self.worker.finish();
        self.session.poll();
    }

    fn add(&mut self, name: &str) -> PageId {
        let id = self.session.add(page(name), None);
        self.save(id, page(name), true);
        id
    }

    fn save(&mut self, id: PageId, page: Page, keeps_secrets: bool) {
        self.session
            .save(&mut self.worker, id, page, keeps_secrets, false);
        self.flush();
    }

    fn load(&mut self, id: PageId) -> Option<Page> {
        self.session.list.current = id;
        self.session.request_page(&mut self.worker);
        self.flush();
        self.session.take_page().map(|loaded| loaded.page)
    }

    fn close(&mut self, keeps_secrets: bool, keeps_others: bool) -> bool {
        self.session
            .close(&mut self.worker, keeps_secrets, keeps_others)
    }

    /// Les fichiers des pages, `.cache` puis `session`.
    fn files(&self) -> Vec<String> {
        let mut names = Vec::new();
        for folder in [CACHE, SESSION] {
            let entries = fs::read_dir(self.folder.path().join(folder).join("jwt"));
            for entry in entries.into_iter().flatten().flatten() {
                names.push(entry.file_name().to_string_lossy().into_owned());
            }
        }
        names.retain(|name| name != "index.cache");
        names.sort();
        names
    }

    fn is_on_disk(&self, text: &str) -> bool {
        [CACHE, SESSION].iter().any(|folder| {
            let entries = fs::read_dir(self.folder.path().join(folder).join("jwt"));
            entries.into_iter().flatten().flatten().any(|entry| {
                let text = text.as_bytes();
                let bytes = fs::read(entry.path()).unwrap_or_default();
                bytes.windows(text.len()).any(|part| part == text)
            })
        })
    }

    /// Un dossier à la place du fichier provisoire : le disque refuse tout.
    fn block_disk(&self, is_blocked: bool) {
        let path = self.folder.path().join(CACHE).join("jwt/writing.tmp");
        if is_blocked {
            fs::create_dir_all(path).expect("blocked disk");
        } else {
            fs::remove_dir(path).expect("free disk");
        }
    }
}

fn page(name: &str) -> Page {
    let mut page = Page::new(name.to_owned());
    page.draft.token = format!("token-of-{name}");
    page.summary.has_text = true;
    page.secret = Some(Secret {
        text: format!("{KEY}-{name}"),
        encoding: Encoding::default(),
        ..Secret::default()
    });
    page
}

// RG-122, RG-132 : une page est relue telle quelle, et n'est plus en mémoire une fois rendue.
#[test]
fn a_page_comes_back_as_it_was() {
    let mut bench = Bench::new();
    let (first, second) = (bench.add("A"), bench.add("B"));
    assert!(bench.session.held.is_empty());
    for (id, name) in [(first, "A"), (second, "B"), (first, "A")] {
        assert!(bench.load(id) == Some(page(name)));
        assert!(bench.session.held.is_empty() && bench.session.loaded.is_none());
    }
}

// RG-134 : les trois choix. Une page épinglée est toujours gardée (RG-119).
#[test]
fn closing_keeps_what_i_asked_for() {
    for keeps_others in [true, false] {
        let mut bench = Bench::new();
        let (_, pinned) = (bench.add("A"), bench.add("B"));
        bench.session.pin(&mut bench.worker, pinned, true);
        bench.flush();
        // RG-131 : déplacée tout de suite.
        assert_eq!(bench.files(), ["1.cache", "2.json"]);
        assert!(bench.close(true, keeps_others));
        bench.restart();
        assert!(!bench.session.news.is_restored);
        assert_eq!(bench.is_on_disk("token-of-A"), keeps_others);
        assert!(bench.is_on_disk("token-of-B"));
        let ids = if keeps_others { vec![2, 1] } else { vec![2] };
        assert_eq!(bench.session.list.ids(), ids);
    }
}

// RG-133, RG-134 : sans fermeture, tout ce qui était enregistré est retrouvé et annoncé.
#[test]
fn an_interrupted_session_is_found_again() {
    let mut bench = Bench::new();
    let first = bench.add("A");
    bench.add("B");
    bench.restart();
    assert!(bench.session.news.is_restored);
    assert_eq!(bench.session.list.ids(), [1, 2]);
    assert!(bench.load(first) == Some(page("A")));
}

// RG-135, RG-161 : disque plein. Rien n'est perdu, et l'appli ne se ferme pas sur une page à garder.
#[test]
fn a_full_disk_loses_nothing() {
    let mut bench = Bench::new();
    let id = bench.add("A");
    bench.block_disk(true);
    let mut changed = page("A");
    changed.draft.token = "token-changed".to_owned();
    bench.save(id, changed.clone(), true);
    assert!(bench.session.news.is_failing);
    assert!(!bench.close(true, true));
    assert!(bench.session.is_open());
    assert!(bench.load(id) == Some(changed.clone()));

    bench.save(id, changed, true);
    bench.block_disk(false);
    bench.session.save_held(&mut bench.worker, true, false);
    bench.flush();
    assert!(!bench.session.news.is_failing);
    assert!(bench.close(true, true));
    assert!(bench.is_on_disk("token-changed"));
}

// RG-161 : une page à ne pas garder n'empêche jamais de fermer.
#[test]
fn a_full_disk_does_not_hold_what_i_discard() {
    let mut bench = Bench::new();
    let id = bench.add("A");
    bench.block_disk(true);
    bench.save(id, page("A"), true);
    assert!(bench.close(true, false));
    assert!(bench.files().iter().all(|name| name == "writing.tmp"));
}

// RG-123 : avec « Non », la clé n'est jamais écrite, mais elle reste jusqu'à la fermeture.
#[test]
fn a_key_can_stay_off_the_disk() {
    let mut bench = Bench::new();
    let id = bench.session.add(page("A"), None);
    bench.save(id, page("A"), false);
    assert!(bench.is_on_disk("token-of-A"));
    assert!(!bench.is_on_disk(KEY));
    assert!(bench.session.has_unsaved_secret(id));
    assert!(bench.load(id) == Some(page("A")));

    // Le réglage change : la clé est écrite, puis retirée tout de suite.
    bench.session.move_secrets(&mut bench.worker, true);
    bench.flush();
    assert!(bench.is_on_disk(KEY));
    bench.session.move_secrets(&mut bench.worker, false);
    bench.flush();
    assert!(!bench.is_on_disk(KEY));
    assert!(bench.load(id) == Some(page("A")));

    assert!(bench.close(false, true));
    assert!(!bench.is_on_disk(KEY));
    bench.restart();
    assert!(bench.load(id).is_some_and(|page| page.secret.is_none()));
}

// RG-116 : la copie est indépendante, pas épinglée, juste sous l'original, et devient la page affichée.
#[test]
fn a_copy_is_independent() {
    let mut bench = Bench::new();
    let (first, second) = (bench.add("A"), bench.add("B"));
    let name = "A (copie)".to_owned();
    bench
        .session
        .duplicate(&mut bench.worker, first, name, false);
    bench.flush();
    let copy = bench.session.list.current;
    assert_eq!(bench.session.list.ids(), [first, copy, second]);
    let mut changed = bench.load(copy).expect("copied page");
    assert_eq!(changed.draft.token, "token-of-A");
    changed.draft.token = "token-changed".to_owned();
    bench.save(copy, changed, true);
    assert!(bench.load(first) == Some(page("A")));

    bench.session.remove(&mut bench.worker, first);
    bench.flush();
    assert_eq!(bench.files(), ["2.cache", "3.cache"]);
    assert!(bench.load(copy).is_some());
}

// RG-120 : une seule page reste, sans épingle ni anciens tokens.
#[test]
fn only_the_current_page_can_be_kept() {
    let mut bench = Bench::new();
    let first = bench.add("A");
    let mut second = page("B");
    second.old_tokens.push(page("old").draft, 0);
    let id = bench.session.add(second.clone(), None);
    bench.save(id, second, true);
    for id in [first, id] {
        bench.session.pin(&mut bench.worker, id, true);
    }
    bench.session.list.current = id;
    bench.session.keep_only_current(&mut bench.worker);
    bench.flush();
    assert_eq!(bench.session.list.ids(), [id]);
    assert!(!bench.is_on_disk("token-of-A") && !bench.is_on_disk("token-of-old"));
    let page = bench.load(id).expect("remaining page");
    assert!(!page.is_pinned && page.old_tokens.is_empty());
}

// RG-124 : une page illisible disparaît de la liste, est annoncée, et les autres s'ouvrent.
#[test]
fn an_unreadable_page_leaves_room_for_the_others() {
    let mut bench = Bench::new();
    let (first, second) = (bench.add("A"), bench.add("B"));
    let path = bench.folder.path().join(CACHE).join("jwt/1.cache");
    fs::write(path, "not a page").expect("damaged page");
    assert!(bench.load(first).is_none());
    assert_eq!(bench.session.news.set_aside, 1);
    assert_eq!(bench.session.list.current, second);
    assert!(bench.load(second) == Some(page("B")));
}

// RG-41, RG-135 : sans dossier modifiable, tout reste en mémoire et la fermeture n'attend rien.
#[test]
fn without_a_folder_the_pages_stay_in_memory() {
    let mut worker = Worker::new(analysis::run);
    let mut session = Session::new(None);
    session.open_now(&mut worker, false);
    let id = session.add(page("A"), None);
    session.save(&mut worker, id, page("A"), true, false);
    session.list.current = id;
    session.request_page(&mut worker);
    assert!(session.take_page().is_some_and(|it| it.page == page("A")));
    assert!(session.close(&mut worker, true, true));
}
