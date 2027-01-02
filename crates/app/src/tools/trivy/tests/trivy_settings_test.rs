//! Le groupe « Trivy » des réglages : bases, espace occupé et notifications (F-58, RG-67, RG-280,
//! RG-286 à RG-294, RG-316 à RG-319).

use eframe::egui::{Shape, TextStyle};

use super::*;
use crate::{
    core::notifications::Outcome,
    tools::trivy::{fake_trivy_test::INSTALL_FAILED, ui::settings_group::base_row::BaseEnd},
};

const UPDATE: &str = "Mettre à jour";
const DOWNLOAD: &str = "Télécharger";
const VALID: &str = "seront peut-être identiques";

impl Bench {
    /// La page Réglages, assez haute pour tout le groupe : dans l'appli, elle défile.
    fn show_settings(&mut self) {
        self.shows_settings.set(true);
        self.harness.set_size(vec2(720.0, 1900.0));
        self.harness.run_steps(4);
    }

    fn show_tool(&mut self) {
        self.shows_settings.set(false);
        self.harness.run_steps(4);
    }

    /// Le bouton de ce nom à cette place : il y en a un par base, dans l'ordre de `Base::ALL`.
    fn click_nth(&mut self, label: &str, place: usize) {
        let buttons: Vec<_> = self.harness.get_all_by_label(label).collect();
        buttons[place].click();
        drop(buttons);
        self.harness.run_steps(4);
    }

    fn are_disabled(&self, label: &str) -> bool {
        let mut buttons = self.harness.get_all_by_label(label);
        buttons.all(|button| button.accesskit_node().is_disabled())
    }

    /// Attend la fin d'un scan, d'un téléchargement ou d'une suppression.
    fn wait_for_end(&mut self) {
        self.wait_until("Trivy never ends", |tool| {
            !tool.is_busy() && tool.cleaning.is_none()
        });
    }

    fn scan_files(&mut self, names: &[&str]) {
        for name in names {
            self.fake.project_file(name, name);
        }
        let folder = self.fake.test.path().join("projet");
        self.look_at(folder);
        self.click(&format!("Scanner {} fichiers", names.len()));
        self.wait_for_end();
    }

    /// Ce qui a été annoncé depuis le dernier appel, en français.
    fn take_news(&self) -> Vec<(Outcome, String, String)> {
        let news = self.news.take();
        news.iter()
            .map(|news| {
                let text = news.text(Language::French);
                (news.outcome, text.title.clone(), text.detail.clone())
            })
            .collect()
    }
}

fn announced(outcome: Outcome, title: &str, detail: &str) -> (Outcome, String, String) {
    (outcome, title.to_owned(), detail.to_owned())
}

// RG-280 : la version livrée, celle du script qui la télécharge.
#[test]
fn the_shipped_version_is_shown() {
    let script = include_str!("../../../../../../scripts/get-trivy.sh");
    assert!(script.contains(&format!("\nversion={TRIVY_VERSION}\n")));
    let mut bench = Bench::new();
    bench.show_settings();
    assert!(bench.has(TRIVY_VERSION));
}

// RG-280 : la date de chaque base, et si elle est encore valable.
#[test]
fn each_base_shows_its_date() {
    let mut bench = Bench::new();
    bench.fake.install(Base::Vulnerabilities, -2);
    bench.fake.uninstall(Base::Java);
    bench.show_settings();
    let day = |hours| {
        let date = chrono::Utc::now() + chrono::TimeDelta::hours(hours);
        Texts::of(Language::French).date(date)
    };
    assert!(bench.has(&format!("Du {}, périmée", day(-26))));
    // Une ligne pour la base, une pour l'espace occupé.
    assert!(bench.harness.query_all_by_label("Absente").count() >= 2);
    bench.show_tool();
    bench.fake.install(Base::Java, 24);
    // Relu à chaque arrivée sur la page.
    bench.show_settings();
    assert!(bench.has(&format!("Du {}, valable jusqu'au {}", day(0), day(24))));
}

// RG-316 : une base valable est reprise, après une question. « Annuler » ne télécharge rien.
#[test]
fn a_valid_base_is_downloaded_again_after_a_question() {
    let mut bench = Bench::new();
    bench.show_settings();
    bench.click_nth(UPDATE, 0);
    assert!(bench.has(VALID) && bench.has("149 Mo à télécharger"));
    bench.click("Annuler");
    assert!(bench.fake.steps().is_empty() && !bench.has(VALID));

    bench.click_nth(UPDATE, 0);
    bench.click(DOWNLOAD);
    bench.wait_for_end();
    assert_eq!(bench.fake.steps(), ["db"]);
    assert!(bench.has("Base de vulnérabilités : téléchargement terminé."));
    let title = "Trivy : téléchargement terminé";
    let expected = announced(Outcome::Success, title, "Base de vulnérabilités");
    assert_eq!(bench.take_news(), [expected]);
}

// RG-316 : périmée, sans question.
#[test]
fn an_outdated_base_is_updated_without_a_question() {
    let mut bench = Bench::new();
    bench.fake.install(Base::Java, -2);
    bench.show_settings();
    bench.click_nth(UPDATE, 1);
    bench.wait_for_end();
    assert_eq!(bench.fake.steps(), ["java-db"]);
}

// RG-317 : absente, avec les trois tailles.
#[test]
fn an_absent_base_can_be_downloaded_from_the_settings() {
    let mut bench = Bench::new();
    bench.fake.uninstall(Base::Java);
    bench.show_settings();
    bench.click(DOWNLOAD);
    assert!(bench.has("976 Mo à télécharger, 1,6 Go sur le disque une fois installée, 3,5 Go"));
    // Celui de la question est affiché en dernier.
    bench.click_nth(DOWNLOAD, 1);
    bench.wait_for_end();
    assert_eq!(bench.fake.steps(), ["java-db"]);
    assert!(bases::read(&bench.fake.folders(), Base::Java).is_some());
}

// RG-318, RG-35 : l'étape et les Mo dans les réglages et dans l'outil, rien d'autre en même temps, puis
// « Annuler » : l'ancienne base et sa date restent, et rien n'est annoncé.
#[test]
fn a_download_is_visible_everywhere_and_can_be_cancelled() {
    let mut bench = Bench::new();
    let progress = "80.00 MiB / 149.44 MiB [--->___] 53.53% ? p/s ?";
    bench.fake.answer("db.err", progress);
    bench.fake.answer("db.wait", "");
    bench.show_settings();
    bench.click_nth(UPDATE, 0);
    bench.click(DOWNLOAD);
    bench.wait_until("no progress", |tool| {
        let followed = tool.followed.as_ref().expect("a download");
        followed.live.progress.snapshot().received.is_some()
    });
    let stage = "Téléchargement de la base de vulnérabilités · 0:0";
    assert!(bench.has(stage) && bench.has("80 Mo sur 149,4 Mo (53 %)"));
    assert!(bench.are_disabled(UPDATE) && bench.are_disabled("Nettoyer"));
    assert!(bench.tool().is_working());
    let closing = bench.harness.state_mut().closing(Language::French);
    assert!(
        closing
            .warning
            .is_some_and(|text| text.contains("téléchargement"))
    );

    bench.show_tool();
    assert!(bench.has(stage) && bench.has("80 Mo sur 149,4 Mo (53 %)"));
    let file = bench.fake.project_file("package-lock.json", "{}");
    bench.drop_files(&[file]);
    assert!(bench.has("Une base est en cours de téléchargement"));
    // Les dates sont relues pendant que celles du disque sont changées.
    bench.show_settings();
    bench.click("Annuler");
    bench.wait_for_end();
    assert!(bench.has("Téléchargement annulé."));
    assert!(bench.has("valable jusqu'au") && !bench.has(", périmée"));
    assert!(!bench.tool().is_working());
    assert!(bench.take_news().is_empty());
}

// RG-16, RG-316 : la raison d'un échec, et ce que devient l'ancienne base.
#[test]
fn a_failed_download_is_explained() {
    let mut bench = Bench::new();
    bench.fake.answer("db.err", NO_NETWORK);
    bench.fake.answer("db.exit", "1");
    bench.show_settings();
    bench.click_nth(UPDATE, 0);
    bench.click(DOWNLOAD);
    bench.wait_for_end();
    assert!(bench.has("Vérifier le réseau") && bench.has("L'ancienne base reste utilisable."));
    let title = "Trivy : échec du téléchargement";
    let expected = announced(Outcome::Error, title, "Base de vulnérabilités");
    assert_eq!(bench.take_news(), [expected]);
    // Dans l'outil aussi : c'est là que mène la notification.
    bench.show_tool();
    assert!(bench.has("Vérifier le réseau"));

    bench.fake.uninstall(Base::Vulnerabilities);
    bench.fake.answer("db.err", INSTALL_FAILED);
    bench.show_settings();
    bench.click(DOWNLOAD);
    bench.click_nth(DOWNLOAD, 1);
    bench.wait_for_end();
    assert!(bench.has("l'installation a échoué") && !bench.has("reste utilisable"));

    bench.free.store(6 * GIGABYTE, Ordering::Relaxed);
    bench.click(DOWNLOAD);
    bench.click_nth(DOWNLOAD, 1);
    bench.wait_for_end();
    // RG-292
    assert!(bench.has("Il faut 7,2 Go libres, dont 5 Go à préserver"));
}

// RG-280 : rien ne se télécharge ni ne se nettoie pendant un scan.
#[test]
fn bases_are_locked_during_a_scan() {
    let mut bench = Bench::new();
    bench.fake.answer("scan.wait", "");
    bench.drop_file("package-lock.json", "{}");
    bench.fake.wait_for("scan");
    bench.show_settings();
    assert!(bench.are_disabled(UPDATE) && bench.are_disabled("Nettoyer"));
}

// RG-41, RG-295 : sans dossier où ranger les bases, rien n'est proposé.
#[test]
fn nothing_is_downloaded_without_a_suitable_folder() {
    let mut bench = Bench::new();
    bench.harness.state_mut().is_on_network = true;
    bench.show_settings();
    assert!(bench.are_disabled(UPDATE));
    let fake = FakeTrivy::new();
    fake.test.set_read_only(true);
    let mut bench = Bench::with(fake, Language::French);
    bench.show_settings();
    assert!(bench.are_disabled(DOWNLOAD));
}

// RG-286, RG-289 : les tailles sont celles du disque, les mêmes dans l'outil et dans les réglages.
#[test]
fn sizes_match_the_disk() {
    fn size_of(folder: &Path) -> u64 {
        let entries = fs::read_dir(folder).expect("readable folder");
        let sizes = entries.map(|entry| {
            let entry = entry.expect("readable entry");
            if entry.path().is_dir() {
                size_of(&entry.path())
            } else {
                entry.metadata().expect("readable").len()
            }
        });
        sizes.sum()
    }
    let mut bench = Bench::new();
    bench.fake.answer("scan.json", VULNERABLE);
    bench.scan_files(&["a/api/package-lock.json", "a/front/package-lock.json"]);
    let folders = bench.fake.folders();
    let bases: u64 = Base::ALL
        .map(|base| size_of(&folders.base(base)))
        .iter()
        .sum();
    let scans = bench.tool().scans.clone().expect("a list");
    let (copies, results) = (scans.copies_folder(), scans.results_folder());
    let total = bases + size_of(&copies) + size_of(&results);
    let expected = Texts::of(Language::French).size(total);
    let expected = format!("Espace occupé : {expected}");
    assert!(bench.space_label().starts_with(&expected));
    let list = scans.list();
    let projects: u64 = list.projects().iter().map(|project| project.bytes()).sum();
    assert_eq!(projects, size_of(&copies) + size_of(&results));
    drop(list);
    bench.show_settings();
    assert!(bench.has(&format!("{expected} · 100 Go libres sur le disque")));
}

// fix-0007 : les quatre lignes ont les mêmes boutons, et leurs descriptions la taille du reste.
#[test]
fn each_line_of_the_disk_space_looks_the_same() {
    for language in [Language::French, Language::English] {
        let mut bench = Bench::with(FakeTrivy::new(), language);
        bench.show_settings();
        let texts = Texts::of(language);
        let open = button(icons::FOLDER_OPEN, &texts.open_location);
        for label in [&texts.clean_up, &open] {
            let buttons = bench.harness.get_all_by_role_and_label(Role::Button, label);
            let widths: Vec<_> = buttons.map(|button| button.rect().width()).collect();
            assert_eq!(widths.len(), 4, "{label}");
            let is_same = |width: &f32| (width - widths[0]).abs() < 0.5;
            assert!(widths.iter().all(is_same), "{label} {widths:?}");
        }
        let body = TextStyle::Body
            .resolve(&bench.harness.ctx.global_style())
            .size;
        let bases = Base::ALL.map(|base| texts.base(base).1);
        for help in bases
            .into_iter()
            .chain([&*texts.copies_help, &*texts.results_help])
        {
            let mut found = Vec::new();
            bench.each_shape(|shape| {
                if let Shape::Text(text) = shape
                    && text.galley.text() == help
                {
                    let sections = &text.galley.job.sections;
                    found.extend(sections.iter().map(|section| section.format.font_id.size));
                }
            });
            assert!(!found.is_empty(), "{help}");
            assert!(found.iter().all(|size| *size == body), "{help} {found:?}");
        }
    }
}

// RG-287, RG-294 : le nettoyage de chaque poste depuis les réglages, et ce qui reste possible ensuite.
#[test]
fn everything_can_be_cleaned_from_the_settings() {
    let mut bench = Bench::new();
    let names = ["a/api/package-lock.json", "a/front/package-lock.json"];
    bench.scan_files(&names);
    bench.show_settings();
    let clean = |bench: &mut Bench, place: usize, question: &str| {
        bench.click_nth("Nettoyer", place);
        assert!(bench.has(question), "{question}");
        bench.click("Supprimer");
        bench.wait_for_end();
    };
    clean(&mut bench, 1, "Supprimer la base Java ?");
    assert_eq!(bases::read(&bench.fake.folders(), Base::Java), None);

    let entries = |bench: &Bench| {
        let scans = bench.tool().scans.as_ref().expect("a list");
        let list = scans.list();
        let entries = list.entries().iter();
        let kept = entries.map(|entry| (entry.copy.is_some(), entry.result.is_some()));
        kept.collect::<Vec<_>>()
    };
    clean(&mut bench, 2, "Supprimer toutes les copies ?");
    assert_eq!(entries(&bench), [(false, true); 2]);
    bench.show_tool();
    assert!(bench.are_disabled("Rescanner la copie : a.api:latest package-lock.json"));
    bench.show_settings();
    clean(&mut bench, 3, "Supprimer tous les résultats ?");
    assert!(entries(&bench).is_empty());
    for name in names {
        assert!(bench.fake.test.path().join("projet").join(name).exists());
    }
}

// RG-294 : un fichier très lourd parmi cent est le premier de la liste, et se supprime seul.
#[test]
fn the_heaviest_file_among_a_hundred_comes_first() {
    let mut bench = Bench::new();
    for index in 0..100 {
        let content = "x".repeat(if index == 57 { 3_000_000 } else { 10 + index });
        let name = format!("lot/m{index:02}/package-lock.json");
        bench.fake.project_file(&name, &content);
    }
    let folder = bench.fake.test.path().join("projet");
    bench.look_at(folder);
    bench.click("Scanner 100 fichiers");
    bench.wait_for_end();
    bench.show_settings();
    bench.click(&button(icons::CARET_RIGHT, "Fichiers copiés"));
    let first = {
        let buttons = bench.harness.get_all_by_role(Role::Button);
        let mut labels = buttons.filter_map(|button| button.accesskit_node().label());
        let first = labels.find(|label| label.contains("package-lock.json"));
        first.expect("a copy")
    };
    assert!(first.contains("lot.m57:latest"), "{first}");
    bench.click(&first);
    bench.wait_for_end();
    let scans = bench.tool().scans.clone().expect("a list");
    let list = scans.list();
    let without = list.entries().iter().filter(|entry| entry.copy.is_none());
    let without: Vec<_> = without.map(|entry| entry.project_and_tag()).collect();
    assert_eq!(without, ["lot.m57:latest"]);
}

// RG-279, RG-319 : une seule annonce par série, avec des nombres et sans aucun nom.
#[test]
fn a_series_is_announced_once_with_numbers() {
    let mut bench = Bench::new();
    let names = ["a/api/package-lock.json", "a/front/package-lock.json"];
    bench.scan_files(&names);
    let done = "Trivy : scan terminé";
    let clean = "2 fichiers · Aucune vulnérabilité";
    assert_eq!(
        bench.take_news(),
        [announced(Outcome::Success, done, clean)]
    );

    bench.fake.answer("scan.json", VULNERABLE);
    bench.scan_files(&names);
    let news = bench.take_news();
    let [(Outcome::Success, title, detail)] = &news[..] else {
        panic!("one success expected: {news:?}");
    };
    assert_eq!(title, done);
    assert!(detail.starts_with("2 fichiers · ") && detail.contains("haute"));
    for name in ["package-lock", "api", "front", "projet"] {
        assert!(!detail.contains(name), "{detail}");
    }

    // RG-255 : rien trouvé, mais rien de prouvé non plus.
    bench.fake.answer("scan.json", DAMAGED);
    bench.scan_files(&names);
    assert_eq!(
        bench.take_news(),
        [announced(Outcome::Success, done, "2 fichiers")]
    );

    bench.fake.answer("scan.exit", "1");
    bench.scan_files(&names);
    let failed = announced(Outcome::Error, "Trivy : échec du scan", "2 fichiers");
    assert_eq!(bench.take_news(), [failed]);
}

// RG-35 : une annulation ne s'annonce pas.
#[test]
fn a_cancelled_scan_is_not_announced() {
    let mut bench = Bench::new();
    bench.fake.answer("scan.wait", "");
    bench.drop_file("package-lock.json", "{}");
    bench.fake.wait_for("scan");
    assert!(bench.tool().is_working());
    bench.click("Annuler");
    bench.harness.state_mut().worker.finish();
    bench.harness.run_steps(3);
    assert!(bench.take_news().is_empty() && !bench.tool().is_working());
}

// RG-67, RG-36 : le réglage rend les annonces muettes, et il est enregistré.
#[test]
fn notifications_can_be_turned_off() {
    let mut bench = Bench::new();
    bench.show_settings();
    let switch = Role::Switch;
    let switch = bench.harness.get_by_role_and_label(switch, "Notifications");
    switch.click();
    bench.harness.run_steps(4);
    let saved = bench.harness.state_mut().changed_settings();
    let saved = saved.expect("a change");
    assert_eq!(saved["notifications"], toml::Value::Boolean(false));
    bench.show_tool();
    bench.drop_file("package-lock.json", "{}");
    bench.settle();
    let news = bench.news.take();
    assert!(news.len() == 1 && news[0].is_silent);
}

// RG-292 : l'espace occupé s'ouvre à mon retour, si le manque de place est arrivé pendant mon absence.
#[test]
fn a_lack_of_space_is_shown_when_i_come_back() {
    let mut bench = Bench::new();
    for base in Base::ALL {
        bench.fake.install(base, -2);
    }
    bench.fake.answer("db.wait", "");
    bench.drop_file("api.jar", "");
    bench.fake.wait_for("db");
    // La place manque avant la seconde base.
    bench.show_settings();
    bench.free.store(5 * GIGABYTE, Ordering::Relaxed);
    bench.fake.forget("db.wait");
    bench.wait_for_end();
    assert_eq!(bench.fake.steps(), ["db"]);
    bench.show_tool();
    assert!(bench.has("Identifie les bibliothèques"));
}

// Les deux langues, à la largeur de la page Réglages : rien ne sort de la page.
#[test]
fn the_group_fits_in_both_languages() {
    for language in Language::ALL {
        let mut bench = Bench::with(FakeTrivy::new(), language);
        bench.harness.state_mut().end = Some(End::Base(BaseEnd::Done(Base::Java)));
        bench.show_settings();
        let texts = Texts::of(language);
        for text in [
            &texts.notifications_help,
            &texts.trivy_version_help,
            &texts.common().update,
            &texts.clean_up,
            &texts.open_location,
            &texts.java_base_help,
        ] {
            let mut found = bench.harness.query_all_by_label_contains(text);
            let area = found.next().unwrap_or_else(|| panic!("no {text}")).rect();
            assert!(
                area.left() >= 0.0 && area.right() <= 720.0,
                "{text} {area:?}"
            );
        }
    }
}
