//! Les groupes de la liste et sa recherche (F-88, F-89).

use eframe::egui::{Event as Input, Key, Modifiers, Shape, vec2};

use super::*;

const WEB: &str = "video/web/package-lock.json";
const API: &str = "video/api/go.mod";
const ROOT: &str = "video/yarn.lock";

impl Bench {
    /// Un groupe de trois projets, dont un à sa racine, et un projet seul.
    fn scan_group(&mut self) {
        self.drop_project(&[WEB, API, ROOT, NPM]);
        self.click("Scanner 4 fichiers");
        self.settle();
    }

    /// Remplace ce qui est cherché, avec le clavier.
    fn search_list(&mut self, text: &str) {
        self.escape();
        let ctrl_f = Input::Key {
            key: Key::F,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::COMMAND,
        };
        self.harness.event(ctrl_f);
        self.harness.run_steps(2);
        if !text.is_empty() {
            self.harness.event(Input::Text(text.to_owned()));
        }
        self.harness.run_steps(3);
    }

    fn files(&self) -> Vec<String> {
        let entries = self.entries().into_iter();
        let mut names: Vec<_> = entries.map(|entry| entry.file_name()).collect();
        names.sort();
        names
    }
}

const WEB_LINE: &str = "video.web:latest package-lock.json";
const API_LINE: &str = "video.api:latest go.mod";
const ROOT_LINE: &str = "projet.video:latest yarn.lock";

// RG-653 à RG-656 : le groupe se replie, le reste à la réouverture, et ses boutons portent sur ses lignes.
#[test]
fn projects_of_one_folder_share_a_card() {
    let mut bench = Bench::new();
    bench.scan_group();
    let top = |bench: &Bench, line: &str| {
        let node = bench.harness.get_by_role_and_label(Role::Button, line);
        node.rect().top()
    };
    let lines = ["video", ROOT_LINE, API_LINE, WEB_LINE];
    let tops = lines.map(|line| top(&bench, line));
    assert!(tops.is_sorted(), "{tops:?}");
    bench.click("video");
    assert!(!bench.has(WEB_LINE) && bench.has(FRONT));
    let mut bench = bench.reopen();
    bench.harness.run_steps(3);
    assert!(!bench.has(WEB_LINE));
    bench.click("video");
    assert!(bench.has(WEB_LINE));
    bench.click(&on(REMOVE, "video"));
    assert!(bench.has("Supprimer le groupe video de la liste ?") && bench.has("3 fichiers"));
    bench.click(REMOVE);
    bench.wait_for_removal();
    assert_eq!(bench.files(), ["package-lock.json"]);
    assert!(bench.has(FRONT));
}

// RG-725 : un espace plus grand autour d'un groupe qu'entre deux fichiers seuls. Les noms sont alignés, et un cran
// plus loin sous un titre. Aucun trait ne sépare deux lignes.
#[test]
fn groups_are_spaced_and_aligned() {
    let mut bench = Bench::new();
    // Assez large pour que tous les dossiers soient écrits.
    bench.harness.set_size(vec2(1400.0, 800.0));
    bench.drop_project(&[WEB, API, ROOT, NPM, "a/seul/package-lock.json"]);
    bench.click("Scanner 5 fichiers");
    bench.settle();
    let row = |line: &str| {
        let node = bench.harness.get_by_role_and_label(Role::Button, line);
        node.rect()
    };
    let rows = [
        "a.seul:latest package-lock.json",
        "demo.front:latest package-lock.json",
        "video",
        ROOT_LINE,
        API_LINE,
        WEB_LINE,
    ];
    let rows = rows.map(row);
    let gaps = rows.windows(2).map(|pair| pair[1].top() - pair[0].bottom());
    let gaps: Vec<_> = gaps.map(f32::round).collect();
    let (files, group) = (gaps[0], gaps[1]);
    assert!(files > 0.0 && group >= files + 8.0, "{gaps:?}");
    assert_eq!(gaps[2..], [0.0; 3]);

    let left = |name: &str| {
        let node = bench.harness.get_by_role_and_label(Role::Label, name);
        node.rect().left().round()
    };
    assert_eq!(left("video"), left("demo / front / package-lock.json"));
    let inside = left("yarn.lock");
    assert!(inside > left("video") + 20.0);
    assert_eq!(inside, left("web / package-lock.json"));
    let group = rows[2].union(rows[5]);
    bench.harness.each_shape(|shape| {
        if let Shape::LineSegment { points, .. } = shape {
            assert!(!group.contains(points[0]), "{points:?}");
        }
    });
}

// RG-658 à RG-660, RG-662 : ce qui est trouvé est déplié, puis tout revient.
#[test]
fn the_list_can_be_searched() {
    let mut bench = Bench::new();
    bench.scan_group();
    bench.click("video");
    bench.search_list("video / w");
    assert!(bench.has(WEB_LINE));
    assert!(!bench.has(API_LINE) && !bench.has(FRONT));
    // Replié pendant la recherche seulement.
    bench.click("video");
    assert!(!bench.has(WEB_LINE));
    bench.search_list("latest");
    assert!(bench.has(API_LINE) && bench.has(FRONT));
    bench.search_list("rien de tel");
    assert!(bench.has("Aucun fichier ne correspond."));
    assert!(bench.is_disabled("Tout supprimer (0)"));
    bench.escape();
    assert!(!bench.has(WEB_LINE) && bench.has(FRONT));
}

// RG-661 : les boutons de toute la liste, avec le nombre de lignes affichées.
#[test]
fn a_search_limits_the_buttons() {
    let mut bench = Bench::new();
    bench.scan_group();
    let has_count = |bench: &Bench| bench.has("Tout rescanner (") || bench.has("Tout supprimer (");
    assert!(!has_count(&bench));
    bench.search_list("package-lock");
    bench.fake.forget("calls");
    bench.click("Tout rescanner (2)");
    bench.settle();
    let scans = bench.fake.steps();
    assert_eq!(
        scans.iter().filter(|step| **step == "scan").count(),
        2,
        "{scans:?}"
    );
    bench.search_list("go.mod");
    bench.click("Tout supprimer (1)");
    assert!(bench.has("les fichiers affichés") && bench.has("1 fichier"));
    bench.click(REMOVE);
    bench.wait_for_removal();
    bench.escape();
    assert!(!has_count(&bench));
    let left = ["package-lock.json", "package-lock.json", "yarn.lock"];
    assert_eq!(bench.files(), left);
    // Le groupe aussi : sa ligne cachée reste.
    bench.search_list("yarn");
    bench.click(&on(REMOVE, "video"));
    bench.click(REMOVE);
    bench.wait_for_removal();
    assert_eq!(bench.files(), ["package-lock.json", "package-lock.json"]);
}

// RG-663
#[test]
fn a_search_ends_with_a_new_scan() {
    let mut bench = Bench::new();
    bench.fake.answer("scan.json", VULNERABLE);
    bench.scan_group();
    bench.search_list("demo");
    bench.click(FRONT);
    bench.wait_until("never read", |tool| {
        tool.opened.as_ref().is_some_and(|one| one.is_read())
    });
    bench.escape();
    assert!(bench.has("Tout rescanner (1)") && !bench.has(WEB_LINE));
    bench.drop_file("autre/outil/Cargo.lock", "");
    bench.settle();
    assert!(bench.has("autre.outil:latest Cargo.lock") && bench.has(WEB_LINE));
}

// RG-04, RG-658 : avec le champ et les nombres, la barre tient dans la fenêtre la plus petite.
#[test]
fn the_search_fits_in_the_smallest_window() {
    let window = Rect::from_min_size(Default::default(), vec2(852.0, 508.0));
    for language in Language::ALL {
        let mut bench = Bench::with(FakeTrivy::new(), language);
        let texts = Texts::of(language);
        bench.drop_project(&[WEB, API]);
        bench.click(&texts.scan(2));
        bench.settle();
        for text in ["", "video"] {
            bench.search_list(text);
            let count = if text.is_empty() { "" } else { " (2)" };
            let field = bench.harness.get_by_role(Role::SearchInput).rect();
            let space = bench.harness.get_by_label(&bench.space_label()).rect();
            let button = |name: &str| {
                let name = format!("{name}{count}");
                bench.harness.get_by_label_contains(&name).rect()
            };
            let (rescan, remove) = (button(&texts.rescan_all), button(&texts.remove_all));
            let places = [field, space, rescan, remove];
            for pair in places.windows(2) {
                assert!(pair[0].right() <= pair[1].left(), "{text:?} {places:?}");
            }
            assert!(window.contains_rect(places[3]), "{places:?}");
        }
    }
}

// RG-659 : dans un dossier, dans un tag et à cheval sur deux dossiers.
#[test]
fn what_is_found_is_highlighted() {
    let mut bench = Bench::new();
    bench.scan_group();
    for (text, is_shown) in [("", false), ("api", true), ("lat", true), ("web/p", true)] {
        bench.search_list(text);
        assert_eq!(bench.highlights() > 0, is_shown, "{text}");
    }
}
