//! Le choix d'un dossier, la liste par projet et ce qui est gardé (F-51, F-53, F-54, F-57).

use std::{fs, sync::atomic::Ordering};

use chrono::{Local, TimeDelta, Utc};
use eframe::egui::{Id, Rect, UiBuilder, accesskit::Role, vec2};
use egui_kittest::{
    Node,
    kittest::{NodeT, Queryable},
};
use egui_phosphor::regular as icons;

use super::{Bench, CLEAN_STATE, POM, button};
use crate::tools::trivy::{
    domain::{
        bases::{self, Base},
        files::tag::DEFAULT_TAG,
        scan_list::{Entry, Problem, State},
        settings::GIGABYTE,
    },
    fake_trivy_test::{FakeTrivy, VULNERABLE},
    *,
};

#[path = "trivy_groups_test.rs"]
mod trivy_groups_test;

const LOCK: &str = "common/common-test/gradle.lockfile";
const JAR: &str = "common/common-test/build/libs/test.jar";
const NPM: &str = "demo/front/package-lock.json";
/// RG-562 : ce projet d'un seul fichier tient sur une ligne.
const FRONT: &str = "demo.front:latest package-lock.json";

const RESCAN: &str = "Rescanner la copie";
const UPDATE: &str = "Mettre à jour depuis l'original";
const REMOVE: &str = "Supprimer";
const OPEN: &str = "Ouvrir le dossier";

impl Bench {
    /// Écrit ces fichiers, puis dépose leur dossier.
    fn drop_project(&mut self, names: &[&str]) {
        for name in names {
            self.fake.project_file(name, name);
        }
        let folder = self.fake.test.path().join("projet");
        self.look_at(folder);
    }

    /// Trois fichiers dans deux projets, scannés avec le tag saisi.
    fn scan_project(&mut self) {
        self.drop_project(&[LOCK, JAR, NPM]);
        self.click("Scanner 3 fichiers");
        self.settle();
    }

    fn set_tag(&mut self, tag: &str) {
        self.harness.state_mut().tag = tag.to_owned();
        self.harness.run_steps(3);
    }

    fn entries(&self) -> Vec<Entry> {
        let scans = self.tool().scans.as_ref().expect("a list");
        scans.list().entries().to_vec()
    }

    fn states(&self) -> Vec<State> {
        self.entries().iter().map(Entry::state).collect()
    }

    fn is_disabled(&self, label: &str) -> bool {
        let node = self.harness.get_by_label(label);
        node.accesskit_node().is_disabled()
    }

    fn wait_for_removal(&mut self) {
        self.wait_until("never removed", |tool| tool.cleaning.is_none());
    }

    /// Ferme l'appli, puis la rouvre dans le même dossier.
    fn reopen(self) -> Self {
        let Self {
            mut harness, fake, ..
        } = self;
        let ctx = harness.ctx.clone();
        assert!(harness.state_mut().close(&ctx, None));
        drop(harness);
        Self::with(fake, Language::French)
    }
}

/// Le nom d'un bouton de la liste, pour un lecteur d'écran.
fn on(action: &str, line: &str) -> String {
    format!("{action} : {line}")
}

// RG-246, RG-248 : tout est coché, puis plus rien. RG-242 : le dossier est rendu avec ses projets.
#[test]
fn the_files_of_a_folder_are_offered() {
    let mut bench = Bench::new();
    bench.drop_project(&[
        LOCK,
        JAR,
        NPM,
        "demo/front/node_modules/a/package-lock.json",
    ]);
    assert!(bench.has(LOCK) && bench.has("common.common-test:latest"));
    assert!(bench.has("demo.front:latest"));
    assert!(!bench.has("node_modules"));
    bench.harness.get_by_label(NPM).click();
    bench.harness.run_steps(3);
    assert!(!bench.is_disabled("Scanner 2 fichiers"));
    let all = "Tout sélectionner";
    bench.harness.get_by_label(all).click();
    bench.harness.run_steps(3);
    assert!(!bench.is_disabled("Scanner 3 fichiers"));
    bench.harness.get_by_label(all).click();
    bench.harness.run_steps(3);
    assert!(bench.is_disabled("Scanner 0 fichiers"));
    bench.click("Fermer");
    assert!(bench.tool().choice.is_none());
    assert!(bench.fake.steps().is_empty() && bench.entries().is_empty());
}

// RG-247 : un tag interdit bloque le scan. Un tag vide vaut `latest`.
#[test]
fn the_tag_applies_to_the_chosen_files() {
    let mut bench = Bench::new();
    bench.set_tag("été");
    bench.drop_project(&[NPM]);
    assert!(bench.has("caractère interdit"));
    assert!(bench.is_disabled("Scanner 1 fichier"));
    bench.set_tag("1.0");
    assert!(bench.has("demo.front:1.0"));
    bench.click("Scanner 1 fichier");
    bench.settle();
    bench.set_tag("");
    bench.scan_project();
    let tags: Vec<_> = bench.entries().into_iter().map(|entry| entry.tag).collect();
    assert_eq!(tags, ["1.0", DEFAULT_TAG, DEFAULT_TAG, DEFAULT_TAG]);
}

// RG-242 : aucun fichier trouvé, et un dossier disparu.
#[test]
fn an_empty_or_absent_folder_is_explained() {
    let mut bench = Bench::new();
    bench.drop_project(&["src/pom.xml", "lisez-moi.txt"]);
    assert!(bench.has("Aucun fichier à scanner"));
    assert!(bench.tool().choice.is_none());
    let absent = bench.fake.test.path().join("absent");
    bench.look_at(absent.clone());
    assert!(bench.has(&format!("inaccessible : {}", absent.display())));
}

// RG-245 : le dossier en cours, « Annuler », puis un autre dossier choisi pendant le parcours.
#[test]
fn a_search_can_be_cancelled_or_replaced() {
    let mut bench = Bench::new();
    bench.fake.project_file(NPM, "{}");
    // Un parcours qui ne finit que si on l'annule.
    let endless = |search: Search, cancel: &crate::core::worker::Cancel| {
        if search.chosen.ends_with("sans-fin") {
            loop {
                cancel.check()?;
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
        }
        folder_search::look_at(&search.chosen, &[], &search.current, cancel)
    };
    bench.harness.state_mut().searcher = Worker::new(endless);
    let endless = bench.fake.test.path().join("sans-fin");
    bench.drop_files(std::slice::from_ref(&endless));
    assert!(bench.has("Recherche dans"));
    bench.click("Annuler");
    assert!(!bench.has("Recherche dans") && bench.tool().choice.is_none());
    bench.drop_files(&[endless]);
    let folder = bench.fake.test.path().join("projet");
    bench.look_at(folder);
    assert!(bench.has("demo.front:latest"));
}

// RG-262, RG-263 : une ligne par fichier, dans deux projets, avec les nombres et la pire gravité.
#[test]
fn scans_are_listed_by_project() {
    let mut bench = Bench::new();
    bench.scan_project();
    assert!(bench.states().iter().all(|state| *state == State::Clean));
    bench.fake.answer("scan.json", VULNERABLE);
    let line = "common.common-test:latest test.jar";
    bench.click(&on(UPDATE, line));
    bench.settle();
    let entries = bench.entries();
    let entry = entries.iter().find(|entry| entry.file_name() == "test.jar");
    let entry = entry.expect("listed");
    let summary = &entry.result.as_ref().expect("a result").summary;
    let State::Found(worst) = entry.state() else {
        panic!("vulnerabilities expected");
    };
    let texts = Texts::of(Language::French);
    // RG-724 : son nom n'est plus écrit, mais un lecteur d'écran le lit sur son icône.
    let name = texts.severity_name(worst);
    let marks = bench.harness.query_all_by_role_and_label(Role::Label, name);
    assert!(marks.count() > 0);
    assert!(!bench.painted().iter().any(|text| text.contains(name)));
    assert!(bench.has(&format!("{}/{}", summary.fixable, summary.total())));
    assert!(bench.has(CLEAN_STATE));
}

// RG-249, RG-256 : le rang, les états d'attente, puis l'annulation. Pas de changement pendant un scan.
#[test]
fn a_series_is_followed_then_cancelled() {
    let mut bench = Bench::new();
    bench.fake.answer("scan.wait", "");
    bench.drop_project(&[LOCK, JAR, NPM]);
    bench.click("Scanner 3 fichiers");
    bench.fake.wait_for("scan");
    bench.harness.run_steps(3);
    assert!(bench.has("1 sur 3 · Analyse"));
    assert!(bench.has("En cours") && bench.has("En attente"));
    assert!(bench.is_disabled(&on(REMOVE, "common.common-test")));
    assert!(bench.is_disabled("Tout supprimer"));
    bench.click("Annuler");
    bench.harness.state_mut().worker.finish();
    bench.harness.run_steps(3);
    let cancelled = State::NoResult(Problem::Cancelled);
    assert_eq!(bench.states(), [cancelled; 3]);
    assert!(bench.has("Annulé"));
    // Sans copie, seule la mise à jour est possible.
    for name in ["common.common-test", FRONT] {
        assert!(bench.is_disabled(&on(RESCAN, name)));
    }
    bench.fake.forget("scan.wait");
    bench.click("Tout mettre à jour");
    bench.settle();
    assert_eq!(bench.states(), [State::Clean; 3]);
}

// RG-266 à RG-268 : pour un projet entier et pour une ligne, puis l'original disparaît.
#[test]
fn a_project_is_rescanned_or_updated() {
    let mut bench = Bench::new();
    bench.scan_project();
    bench.fake.project_file(NPM, "nouveau");
    bench.click(&on(RESCAN, FRONT));
    bench.settle();
    assert_eq!(bench.fake.noted("scanned"), NPM);
    bench.click(&on(UPDATE, FRONT));
    bench.settle();
    assert_eq!(bench.fake.noted("scanned"), "nouveau");
    fs::remove_dir_all(bench.fake.test.path().join("projet")).expect("removed");
    bench.fake.forget("calls");
    bench.click(&on(UPDATE, "common.common-test"));
    bench.settle();
    assert!(bench.has("2 fichiers n'ont pas pu être scannés"));
    assert!(bench.has("Fichier introuvable"));
    // RG-288 : les anciens résultats sont toujours là.
    assert_eq!(bench.states(), [State::Clean; 3]);
    assert!(bench.fake.steps().is_empty());
    bench.click("Tout rescanner");
    bench.settle();
    assert_eq!(bench.fake.steps().len(), 3);
}

// RG-268 : la question pour un projet et pour tout, pas pour une ligne. L'original reste.
#[test]
fn lines_are_removed_but_never_the_original() {
    let mut bench = Bench::new();
    bench.scan_project();
    let project = on(REMOVE, "common.common-test");
    bench.click(&project);
    assert!(bench.has("Supprimer common.common-test de la liste ?"));
    bench.click("Annuler");
    assert_eq!(bench.entries().len(), 3);
    bench.click(&project);
    bench.click(REMOVE);
    bench.wait_for_removal();
    assert_eq!(bench.entries().len(), 1);
    bench.scan_project();
    bench.click(&on(REMOVE, "common.common-test:latest test.jar"));
    bench.wait_for_removal();
    assert_eq!(bench.entries().len(), 2);
    bench.click("Tout supprimer");
    bench.click(REMOVE);
    bench.wait_for_removal();
    assert!(bench.entries().is_empty() && bench.has("le déposer ici"));
    for name in [LOCK, JAR, NPM] {
        assert!(bench.fake.test.path().join("projet").join(name).exists());
    }
    // RG-277 : les bases ne contiennent rien de personnel.
    for base in Base::ALL {
        assert!(bases::read(&bench.fake.folders(), base).is_some());
    }
    let session = bench.fake.test.path().join("session/trivy");
    for folder in ["files", "results"] {
        let left = fs::read_dir(session.join(folder)).expect("readable");
        assert_eq!(left.count(), 0, "{folder}");
    }
}

// RG-277, RG-301 : fermer sans question, puis rouvrir. Le projet replié et le dossier sont retenus.
#[test]
fn everything_is_kept_without_asking() {
    let mut bench = Bench::new();
    bench.fake.answer("scan.json", VULNERABLE);
    bench.scan_project();
    bench.click("common.common-test");
    assert!(!bench.has("gradle.lockfile"));
    let before = bench.entries();
    let closing = bench.harness.state_mut().closing(Language::French);
    assert_eq!(closing, Closing::default());
    let mut bench = bench.reopen();
    assert_eq!(bench.entries(), before);
    assert!(bench.has("package-lock.json") && !bench.has("gradle.lockfile"));
    let folder = bench.fake.test.path().join("projet");
    let scans = bench.tool().scans.as_ref().expect("a list");
    assert_eq!(scans.list().last_folder.as_deref(), Some(&*folder));
    bench.click("common.common-test");
    bench.open_result();
    bench.click("Tout déplier");
    assert!(bench.detail().contains("CVE-2020-8203"));
    bench.escape();
    assert!(!bench.detail().contains("CVE-2020-8203") && bench.has("gradle.lockfile"));
}

// RG-278 : le résultat abîmé se voit en l'ouvrant, et la ligne reste.
#[test]
fn a_damaged_result_is_to_be_rescanned() {
    let mut bench = Bench::new();
    bench.scan_project();
    let number = bench.entries()[0].result.as_ref().expect("a result").number;
    let path = format!("session/trivy/results/{number}.json");
    fs::write(bench.fake.test.path().join(path), "{").expect("written");
    let line = "common.common-test:latest test.jar";
    let entries = bench.entries();
    let name = format!(
        "{} {}",
        entries[0].project_and_tag(),
        entries[0].file_name()
    );
    assert_eq!(name, line);
    bench.click(&name);
    bench.wait_until("never read", |tool| tool.opened.is_none());
    assert!(bench.has("À rescanner"));
    bench.click(&on(RESCAN, line));
    bench.settle();
    assert_eq!(bench.states(), [State::Clean; 3]);
}

#[test]
fn an_unreadable_list_is_announced() {
    let fake = FakeTrivy::new();
    let session = fake.test.path().join("session/trivy");
    fs::create_dir_all(session.join("files/7")).expect("folder created");
    fs::write(session.join("list.json"), "{").expect("written");
    let mut bench = Bench::with(fake, Language::French);
    assert!(bench.has("La liste conservée était illisible"));
    bench.harness.state_mut().worker.finish();
    // Rien n'est supprimé : ces fichiers ne sont peut-être pas en trop.
    assert!(session.join("files/7").exists());
}

// RG-284 : un nouveau scan remplace le résultat ouvert, et une suppression le ferme.
#[test]
fn the_opened_result_follows_its_line() {
    let mut bench = Bench::new();
    bench.drop_file("package-lock.json", "{}");
    bench.settle();
    bench.open_result();
    assert!(bench.has(CLEAN_STATE));
    bench.fake.answer("scan.json", VULNERABLE);
    let id = bench.entries()[0].id;
    let ctx = bench.harness.ctx.clone();
    let act = |bench: &mut Bench, action: fn(EntryId) -> ui::actions::Action| {
        let ui = Ui::new(ctx.clone(), Id::unique("test"), UiBuilder::new());
        let texts = Texts::of(Language::French);
        bench.harness.state_mut().act(&ui, texts, action(id));
    };
    act(&mut bench, |id| ui::actions::Action::Update(vec![id]));
    bench.settle();
    bench.wait_until("never read", |tool| {
        tool.opened.as_ref().is_some_and(|opened| opened.is_read())
    });
    bench.click("Tout déplier");
    assert!(bench.detail().contains("CVE-2020-8203"));
    act(&mut bench, |id| {
        ui::actions::Action::Remove(ui::questions::Removal::Lines(vec![id]))
    });
    bench.wait_for_removal();
    assert!(bench.tool().opened.is_none());
}

// RG-286, RG-287, RG-294 : un fichier très lourd parmi les autres, en premier, puis supprimé seul.
#[test]
fn the_heaviest_files_come_first() {
    let mut bench = Bench::new();
    let heavy = "x".repeat(3 * 1024 * 1024);
    bench.fake.project_file("demo/api/lourd.jar", &heavy);
    for number in 0..100 {
        bench
            .fake
            .project_file(&format!("demo/api/{number}.jar"), "léger");
    }
    bench.drop_project(&[]);
    bench.click("Scanner 101 fichiers");
    bench.settle();
    let entries = bench.entries();
    assert_eq!(entries.len(), 101);
    let on_disk = |bench: &Bench| {
        let scans = bench.tool().scans.as_ref().expect("a list");
        let copies = fs::read_dir(scans.copies_folder()).expect("readable");
        copies.count()
    };
    assert_eq!(on_disk(&bench), 101);
    bench.open_space();
    bench.click(&button(icons::CARET_RIGHT, "Fichiers copiés"));
    let block = "Fichiers copiés, demo.api:latest · lourd.jar";
    let first = bench
        .harness
        .get_all_by_label_contains("Supprimer : Fichiers");
    let first = first.map(|node| node.accesskit_node().label().unwrap_or_default());
    assert_eq!(first.collect::<Vec<_>>()[0], on(REMOVE, block));
    // À la taille minimale, le panneau défile : la ligne sous la liste la fait monter.
    bench
        .harness
        .get_by_label(&button(icons::CARET_RIGHT, "Résultats"))
        .scroll_to_me();
    bench.harness.run_steps(4);
    bench.click(&on(REMOVE, block));
    bench.wait_for_removal();
    assert_eq!(on_disk(&bench), 100);
    // Son résultat reste, mais il n'y a plus rien à rescanner.
    let entries = bench.entries();
    let heavy = entries
        .iter()
        .find(|entry| entry.file_name() == "lourd.jar");
    let heavy = heavy.expect("still listed");
    assert!(heavy.copy.is_none() && heavy.state() == State::Clean);
}

// RG-287 : nettoyer toutes les copies, puis tous les résultats, avec confirmation.
#[test]
fn copies_and_results_are_cleaned() {
    let mut bench = Bench::new();
    bench.scan_project();
    let clean = |bench: &mut Bench, index: usize, title: &str| {
        bench.open_space();
        // À la taille minimale, le panneau défile.
        let clean = |bench: &Bench, act: fn(&Node<'_>)| {
            let mut buttons = bench.harness.get_all_by_label("Nettoyer");
            act(&buttons.nth(index).expect("the button"));
        };
        clean(bench, |button| button.scroll_to_me());
        bench.harness.run_steps(4);
        clean(bench, |button| button.click());
        bench.harness.run_steps(4);
        assert!(bench.has(title));
        bench.click(REMOVE);
        bench.wait_for_removal();
    };
    clean(&mut bench, 2, "Supprimer toutes les copies ?");
    assert!(bench.entries().iter().all(|entry| entry.copy.is_none()));
    assert_eq!(bench.states(), [State::Clean; 3]);
    assert!(bench.has("Copie supprimée"));
    assert!(bench.is_disabled(&on(RESCAN, FRONT)));
    clean(&mut bench, 3, "Supprimer tous les résultats ?");
    assert!(bench.entries().is_empty());
}

// RG-285 : une seule question pour toute une série, aussi pour « Tout rescanner ».
#[test]
fn a_series_asks_only_once() {
    let mut bench = Bench::new();
    bench.fake.project_file("a/pom.xml", POM);
    bench.fake.project_file("b/pom.xml", POM);
    bench.drop_project(&[]);
    bench.click("Scanner 2 fichiers");
    bench.click("Scanner sans réseau");
    bench.settle();
    assert_eq!(bench.fake.steps().len(), 2);
    bench.click("Tout rescanner");
    assert!(bench.has("Contacter les dépôts Maven publics ?"));
    bench.click("Scanner sans réseau");
    bench.settle();
    assert_eq!(bench.fake.steps().len(), 4);
}

// RG-04 : à la taille minimale, chaque colonne garde sa place, même avec des noms très longs.
#[test]
fn the_list_fits_in_the_smallest_window() {
    let window = Rect::from_min_size(Default::default(), vec2(852.0, 508.0));
    for language in Language::ALL {
        let mut bench = Bench::with(FakeTrivy::new(), language);
        let texts = Texts::of(language);
        bench.fake.answer("scan.json", VULNERABLE);
        bench.set_tag(&"1.0-tres-long".repeat(4));
        let long = "nom-tres-long".repeat(10);
        bench.drop_project(&[&format!("{long}/{long}/{long}.jar")]);
        let area = |bench: &Bench, text: &str| {
            let mut found = bench.harness.query_all_by_label_contains(text);
            found.next().unwrap_or_else(|| panic!("no {text}")).rect()
        };
        for text in [&*texts.scan_one, icons::ARROW_RIGHT, &*texts.common().close] {
            assert!(window.contains_rect(area(&bench, text)), "{text}");
        }
        bench.click(&texts.scan_one);
        bench.settle();
        let titles = [
            &*texts.file_column,
            &*texts.critical_column,
            &*texts.high_column,
            &*texts.medium_column,
            &*texts.low_column,
            &*texts.fixable_column,
        ];
        let titles = titles.map(|title| {
            let title = bench.harness.get_all_by_label(title).last();
            title.expect("a title").rect()
        });
        for pair in titles.windows(2) {
            assert!(pair[0].right() <= pair[1].left(), "{pair:?}");
        }
        for text in [&texts.rescan_all, &texts.remove_all, "8/8", &texts.rescan] {
            let area = area(&bench, text);
            assert!(window.contains_rect(area), "{text} {area:?}");
        }
        // RG-650 : entre la date et les trois autres boutons.
        // Une seconde ou plus a pu passer depuis le scan.
        let now = Utc::now();
        let ages = (0..60).map(|seconds| texts.age(now - TimeDelta::seconds(seconds), now));
        let shown = ages.into_iter().find(|age| {
            let mut found = bench.harness.query_all_by_label(age);
            found.next().is_some()
        });
        let date = area(&bench, &shown.expect("the age of the scan"));
        let folder = area(&bench, &format!("{} :", texts.open_folder));
        let rescan = area(&bench, &format!("{} :", texts.rescan));
        assert!(date.right() <= folder.left(), "{date:?} {folder:?}");
        assert!(folder.right() <= rescan.left(), "{folder:?} {rescan:?}");
    }
}

// RG-264 : le chemin distingue deux projets du même nom. Un nom unique n'en a pas besoin.
#[test]
fn projects_with_the_same_name_show_their_path() {
    let mut bench = Bench::new();
    bench.drop_project(&["a/demo/api/pom.xml", "b/demo/api/pom.xml", NPM]);
    bench.click("Scanner 3 fichiers");
    bench.click("Scanner sans réseau");
    bench.settle();
    let root = bench.fake.test.path().join("projet");
    for (folder, count) in [("a/demo/api", 1), ("b/demo/api", 1), ("demo/front", 0)] {
        let path = root.join(folder).display().to_string();
        let shown = bench.harness.query_all_by_label(&path).count();
        assert_eq!(shown, count, "{folder}");
    }
}

// RG-291, RG-292 : sans assez de place, on peut encore lire un résultat et nettoyer.
#[test]
fn a_full_disk_only_prevents_scans() {
    let mut bench = Bench::new();
    bench.fake.answer("scan.json", VULNERABLE);
    bench.scan_project();
    bench.fake.forget("calls");
    bench.free.store(5 * GIGABYTE, Ordering::Relaxed);
    bench.click("Tout rescanner");
    bench.settle();
    assert!(bench.has("espace insuffisant sur le disque"));
    assert!(bench.fake.steps().is_empty());
    // Le détail de l'espace occupé s'est ouvert tout seul.
    let buttons: Vec<_> = bench.harness.get_all_by_label("Nettoyer").collect();
    buttons[2].click();
    bench.harness.run_steps(4);
    bench.click(REMOVE);
    bench.wait_for_removal();
    assert!(bench.entries().iter().all(|entry| entry.copy.is_none()));
    bench.open_result();
    bench.click("Tout déplier");
    assert!(bench.detail().contains("CVE-2020-8203"));
}

// RG-267 : la raison d'un échec est visible en entier, entre sa ligne et le projet suivant.
#[test]
fn the_reason_of_a_failure_is_not_covered() {
    let mut bench = Bench::new();
    bench.fake.answer("scan.json", VULNERABLE);
    bench.scan_project();
    fs::remove_dir_all(bench.fake.test.path().join("projet")).expect("removed");
    bench.click("Tout mettre à jour");
    bench.settle();
    let area = |label: &str| {
        let line = bench.harness.get_by_role_and_label(Role::Button, label);
        line.rect()
    };
    let reasons = bench
        .harness
        .get_all_by_label_contains("Fichier introuvable");
    let reasons: Vec<_> = reasons.map(|node| node.rect()).collect();
    assert_eq!(reasons.len(), 3);
    let line = area("common.common-test:latest gradle.lockfile");
    let project = area(FRONT);
    assert!(line.contains_rect(reasons[1]), "{line:?} {reasons:?}");
    assert!(line.bottom() <= project.top(), "{line:?} {project:?}");
}

// RG-305 : les copies gardées par l'appli ne sont jamais prises pour un projet.
#[test]
fn the_copies_of_the_app_are_not_scanned() {
    let mut bench = Bench::new();
    bench.scan_project();
    // Le dossier de l'appli, avec le projet à côté de `session/`.
    let root = bench.fake.test.path().to_owned();
    bench.look_at(root);
    assert!(!bench.has("files."));
    bench.click("Scanner 3 fichiers");
    bench.settle();
    assert_eq!(bench.entries().len(), 3);
    let scans = bench.tool().scans.clone().expect("a list");
    let copy = scans.copy_of(&bench.entries()[0]).expect("a copy");
    for chosen in [copy, scans.copies_folder()] {
        bench.look_at(chosen);
        assert!(bench.has("copie conservée par l'application"));
        assert!(bench.tool().choice.is_none());
    }
}

// RG-266 : à chaque niveau, « Rescanner » lit la copie, et « Mettre à jour » l'original.
#[test]
fn every_button_reads_the_right_file() {
    for (rescan, update) in [
        (on(RESCAN, FRONT), on(UPDATE, FRONT)),
        (on(RESCAN, "demo.front"), on(UPDATE, "demo.front")),
        ("Tout rescanner".to_owned(), "Tout mettre à jour".to_owned()),
    ] {
        let mut bench = Bench::new();
        bench.fake.project_file(NPM, "ancien");
        let folder = bench.fake.test.path().join("projet");
        // Deux tags : le projet a aussi son titre (RG-562).
        for tag in ["1.0", ""] {
            bench.set_tag(tag);
            bench.look_at(folder.clone());
            bench.click("Scanner 1 fichier");
            bench.settle();
        }
        let original = bench.fake.project_file(NPM, "nouveau");
        bench.click(&rescan);
        bench.settle();
        assert_eq!(bench.fake.noted("scanned"), "ancien", "{rescan}");
        bench.click(&update);
        bench.settle();
        assert_eq!(bench.fake.noted("scanned"), "nouveau", "{update}");
        // L'original supprimé : seul « Mettre à jour » échoue.
        fs::remove_file(original).expect("removed");
        bench.click(&rescan);
        bench.settle();
        assert!(!bench.has("Fichier introuvable"), "{rescan}");
        bench.click(&update);
        bench.settle();
        assert!(bench.has("Fichier introuvable"), "{update}");
    }
}

// RG-307 : la copie absente, puis illisible, a son propre message. L'ancien résultat reste (RG-288), et
// « Mettre à jour » refait la copie.
#[cfg(unix)]
#[test]
fn a_lost_copy_has_its_own_message() {
    use std::os::unix::fs::PermissionsExt as _;
    let line = FRONT;
    let lose: [fn(&std::path::Path); 2] = [
        |copy| fs::remove_file(copy).expect("removed"),
        |copy| fs::set_permissions(copy, fs::Permissions::from_mode(0o000)).expect("locked"),
    ];
    for lose in lose {
        let mut bench = Bench::new();
        bench.fake.project_file(NPM, "{}");
        let folder = bench.fake.test.path().join("projet");
        bench.look_at(folder);
        bench.click("Scanner 1 fichier");
        bench.settle();
        let scans = bench.tool().scans.clone().expect("a list");
        let copy = scans.copy_of(&scans.list().entries()[0]);
        lose(&copy.expect("a copy"));
        bench.click(&on(RESCAN, line));
        bench.settle();
        let reason = "la copie conservée est absente ou illisible";
        assert!(bench.has(reason));
        assert!(!bench.has("Fichier introuvable"));
        // Sous la ligne, à la taille minimale (RG-04) : une marge à droite, donc rien n'est coupé.
        let row = bench.harness.get_by_role_and_label(Role::Button, line);
        let mut reasons = bench.harness.get_all_by_label_contains(reason);
        let is_whole = reasons.any(|node| {
            let area = node.rect();
            row.rect().contains_rect(area) && area.right() < row.rect().right() - 20.0
        });
        assert!(is_whole);
        drop(reasons);
        assert!(scans.list().entries()[0].result.is_some());
        bench.click(&on(UPDATE, line));
        bench.settle();
        assert!(!bench.has(reason));
        bench.click(&on(RESCAN, line));
        bench.settle();
        assert!(!bench.has(reason));
    }
}

// RG-306 : l'âge du scan pendant un jour, puis sa date et son heure, sans être coupées.
#[test]
fn the_age_of_a_scan_is_shown() {
    let mut bench = Bench::new();
    bench.drop_file("package-lock.json", "{}");
    bench.settle();
    assert!(bench.has("maintenant") || bench.has("il y a"));
    let now = Utc::now();
    let mut shown = |age: TimeDelta, text: &str| {
        let scans = bench.tool().scans.clone().expect("a list");
        for entry in scans.list().entries_mut() {
            entry.result.as_mut().expect("a result").scanned_at = now - age;
        }
        bench.harness.run_steps(3);
        assert!(bench.has(text), "{text}");
        bench.harness.get_by_label_contains(text).rect()
    };
    shown(TimeDelta::minutes(5), "il y a 5 min");
    shown(TimeDelta::hours(23), "il y a 23 h");
    let old = now - TimeDelta::days(3);
    let date = old
        .with_timezone(&Local)
        .format("%Y-%m-%d %H:%M")
        .to_string();
    let area = shown(TimeDelta::days(3), &date);
    // La colonne fait 124 : à cette largeur, le texte serait coupé.
    assert!(area.width() < 123.0, "{area:?}");
}

// RG-650 à RG-652 : le dossier d'origine, même pendant un scan et sans copie. Absent, il n'est pas créé.
#[test]
fn the_original_folder_is_opened() {
    let mut bench = Bench::new();
    bench.scan_project();
    // Le projet de deux fichiers n'a pas ce bouton sur son titre.
    let count = bench.harness.query_all_by_label_contains(OPEN).count();
    assert_eq!(count, 3);
    let original = bench.fake.test.path().join("projet/demo/front");
    let open = on(OPEN, FRONT);
    let opened = |bench: &mut Bench| {
        bench.click(&open);
        bench.wait_until("never opened", |tool| tool.opening_folder.is_none());
        !bench.has("Dossier introuvable")
    };
    // Le fichier a disparu, pas son dossier.
    fs::remove_file(original.join("package-lock.json")).expect("removed");
    assert!(opened(&mut bench));
    let scans = bench.tool().scans.clone().expect("a list");
    fs::remove_dir_all(scans.copies_folder()).expect("removed");
    assert!(opened(&mut bench));
    fs::remove_dir(&original).expect("removed");
    assert!(!opened(&mut bench));
    assert!(bench.has(&format!("inaccessible : {}.", original.display())));
    assert!(!original.exists());
}

// RG-651
#[test]
fn the_folder_button_works_during_a_scan() {
    let mut bench = Bench::new();
    bench.scan_project();
    bench.fake.answer("scan.wait", "");
    bench.click(&on(RESCAN, FRONT));
    bench.fake.wait_for("scan");
    assert!(bench.tool().is_scanning && bench.is_disabled(&on(UPDATE, FRONT)));
    assert!(!bench.is_disabled(&on(OPEN, FRONT)));
    bench.fake.forget("scan.wait");
    bench.settle();
}
