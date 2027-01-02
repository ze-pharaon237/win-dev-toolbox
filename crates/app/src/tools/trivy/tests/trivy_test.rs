//! L'outil entier, avec un faux Trivy, un faux disque et une fausse fenêtre de choix.

use std::{
    cell::{Cell, RefCell},
    fs,
    ops::{Deref, DerefMut},
    path::Path,
    rc::Rc,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
};

use eframe::egui::{
    Event as Input, Key, Modifiers, Pos2, Rect, TextEdit, accesskit::Role, pos2, vec2,
};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_phosphor::regular as icons;

use super::{
    domain::{
        bases::{self, Base},
        results::library_groups::FixScope,
        settings::{BaseUpdates, GIGABYTE, MavenAccess},
    },
    fake_trivy_test::{CLEAN, DAMAGED, FakeTrivy, NO_NETWORK, VULNERABLE},
    ui::trivy_messages,
    *,
};
use crate::test_bench::{Drawn, FakeDrop, ToolWindow, WindowBuilder, logger, show_all_settings};

#[path = "trivy_detail_test.rs"]
mod trivy_detail_test;
#[path = "trivy_layout_test.rs"]
mod trivy_layout_test;
/// Ici pour être ignoré avec les autres tests d'interface dans la CI (ADR 0001).
#[path = "trivy_list_test.rs"]
mod trivy_list_test;
#[path = "trivy_search_test.rs"]
mod trivy_search_test;
#[path = "trivy_settings_test.rs"]
mod trivy_settings_test;

pub const CLEAN_STATE: &str = "Aucune vulnérabilité";
pub const POM: &str = "<project></project>";

/// L'outil seul, dans la place que lui laisse l'appli à sa taille minimale (RG-04).
pub struct Bench {
    pub harness: ToolWindow<TrivyTool>,
    pub fake: FakeTrivy,
    /// Le prochain choix fait dans la fenêtre de Windows.
    pub picked: Arc<Mutex<Option<PathBuf>>>,
    pub free: Arc<AtomicU64>,
    /// La page Réglages est affichée, à la place de l'outil.
    pub shows_settings: Rc<Cell<bool>>,
    /// Ce que l'outil a annoncé.
    pub news: Rc<RefCell<Vec<News>>>,
}

// `Deref` : ce que `Bench` n'a pas est cherché dans le banc commun.
impl Deref for Bench {
    type Target = ToolWindow<TrivyTool>;
    fn deref(&self) -> &Self::Target {
        &self.harness
    }
}

impl DerefMut for Bench {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.harness
    }
}

impl Bench {
    pub fn new() -> Self {
        Self::with(FakeTrivy::new(), Language::French)
    }

    pub fn with(fake: FakeTrivy, language: Language) -> Self {
        let folder = fake.test.app_folder();
        let picked = Arc::new(Mutex::new(None));
        let free = Arc::new(AtomicU64::new(100 * GIGABYTE));
        let (choice, space) = (Arc::clone(&picked), Arc::clone(&free));
        let tool = TrivyTool::with(
            logger(&folder),
            folder.writable_root(),
            Arc::new(move |_| Some(space.load(Ordering::Relaxed))),
            Arc::new(move |_: &Wanted| choice.lock().expect("not poisoned").take()),
        );
        let shows_settings = Rc::new(Cell::new(false));
        let news: Rc<RefCell<Vec<News>>> = Rc::default();
        let (is_settings, received) = (Rc::clone(&shows_settings), Rc::clone(&news));
        let window = WindowBuilder::new().drawn(Drawn::Images(3));
        let harness = window.build(tool, move |ui, tool: &mut TrivyTool| {
            // Comme l'appli, avant chaque image.
            received.borrow_mut().extend(tool.follow(ui.ctx()));
            if is_settings.get() {
                show_all_settings(ui, tool, language);
            } else {
                tool.ui(ui, language);
            }
        });
        Self {
            harness,
            fake,
            picked,
            free,
            shows_settings,
            news,
        }
    }

    pub fn tool(&self) -> &TrivyTool {
        self.harness.state()
    }

    pub fn settings(&mut self) -> &mut TrivySettings {
        &mut self.harness.state_mut().settings
    }

    pub fn drop_files(&mut self, files: &[PathBuf]) {
        let files = files
            .iter()
            .map(|file| Arc::new(FakeDrop(file.clone())) as _);
        self.harness.input_mut().dropped_files = files.collect();
        self.harness.run_steps(3);
    }

    /// Dépose un fichier ou un dossier, et attend ce qui y est trouvé.
    pub fn look_at(&mut self, chosen: PathBuf) {
        self.drop_files(&[chosen]);
        self.wait_until("the search never ends", |tool| tool.searching.is_none());
    }

    /// RG-302 : dépose un fichier, puis clique sur « Scanner 1 fichier ».
    pub fn drop_file(&mut self, name: &str, content: &str) {
        let file = self.fake.project_file(name, content);
        self.look_at(file);
        self.click_first(["Scanner 1 fichier", "Scan 1 file"]);
    }

    /// Le bouton dans la langue de l'outil.
    pub fn click_first(&mut self, labels: [&str; 2]) {
        let buttons = self.harness.get_all_by_role(Role::Button);
        let labels = buttons
            .filter_map(|button| button.accesskit_node().label())
            .filter(|label| labels.contains(&label.as_str()));
        let label = labels.collect::<Vec<_>>().pop().expect("the button");
        self.click(&label);
    }

    /// Ouvre le résultat de la première ligne (RG-303).
    pub fn open_result(&mut self) {
        let label = {
            let scans = self.tool().scans.as_ref().expect("a list");
            let list = scans.list();
            let entry = &list.entries()[0];
            format!("{} {}", entry.project_and_tag(), entry.file_name())
        };
        self.click(&label);
        self.harness.run_steps(3);
        self.wait_until("the result never comes", |tool| {
            tool.opened.as_ref().is_some_and(|opened| opened.is_read())
        });
    }

    /// Attend la fin du scan, puis dessine son résultat.
    pub fn settle(&mut self) {
        self.wait_until("the scan never ends", |tool| !tool.is_scanning);
    }

    /// Le détail du résultat ouvert, vide s'il n'y en a pas.
    pub fn detail(&self) -> &str {
        let opened = self.tool().opened.as_ref();
        opened.map_or("", |opened| opened.libraries().text())
    }

    pub fn has(&self, text: &str) -> bool {
        self.harness
            .query_all_by_label_contains(text)
            .next()
            .is_some()
    }

    pub fn shows_messages(&self) -> bool {
        let mut fields = self.harness.query_all_by_role(Role::MultilineTextInput);
        fields.next().is_some()
    }

    pub fn messages(&self) -> String {
        let field = self.harness.get_by_role(Role::MultilineTextInput);
        field.accesskit_node().value().unwrap_or_default()
    }

    pub fn click(&mut self, label: &str) {
        self.harness
            .get_by_role_and_label(Role::Button, label)
            .click();
        self.harness.run_steps(4);
    }

    pub fn escape(&mut self) {
        self.harness.event(Input::Key {
            key: Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        });
        self.harness.run_steps(3);
    }

    pub fn open_space(&mut self) {
        let label = self.space_label();
        self.click(&label);
    }

    pub fn space_label(&self) -> String {
        let buttons = self.harness.get_all_by_role(Role::Button);
        let mut labels = buttons.filter_map(|button| button.accesskit_node().label());
        let label = labels.find(|label| {
            let starts = ["Espace occupé", "Space used"];
            starts.iter().any(|start| label.starts_with(start))
        });
        label.expect("the space button")
    }
}

pub fn button(icon: &str, text: &str) -> String {
    format!("{icon} {text}")
}

// RG-240, RG-255 : un fichier déposé est scanné.
#[test]
fn a_dropped_file_is_scanned() {
    let mut bench = Bench::new();
    assert!(bench.has("le déposer ici"));
    bench.drop_file("package-lock.json", "{}");
    bench.settle();
    assert!(bench.has(CLEAN_STATE));
    assert!(bench.has("package-lock.json"));
    assert!(!bench.has("le déposer ici"));
}

// RG-240 : choisi avec la fenêtre de Windows, qui peut aussi être annulée.
#[test]
fn a_picked_file_is_scanned() {
    let mut bench = Bench::new();
    let file = button(icons::FILE, "Fichier…");
    bench.click(&file);
    bench.wait_until("the dialog stays open", |tool| tool.picking.is_none());
    assert!(bench.tool().followed.is_none());
    let path = bench.fake.project_file("gradle.lockfile", "");
    *bench.picked.lock().expect("not poisoned") = Some(path);
    bench.click(&file);
    bench.wait_until("nothing was picked", |tool| tool.choice.is_some());
    bench.click("Scanner 1 fichier");
    bench.settle();
    assert!(bench.has(CLEAN_STATE));
}

// RG-636 : le refus cite les fichiers acceptés. Rien n'est lancé.
#[test]
fn another_file_is_refused_with_the_list() {
    let mut bench = Bench::new();
    let file = bench.fake.project_file("package.json", "");
    bench.look_at(file);
    for name in [
        "package-lock.json",
        "gradle.lockfile",
        "pom.xml",
        ".jar",
        "requirements.txt",
        "go.mod",
        "Manifest.toml",
    ] {
        assert!(bench.has(name), "{name}");
    }
    assert!(bench.has("n'est pas accepté"));
    let files = ["a.jar", "b.jar"].map(|name| bench.fake.project_file(name, ""));
    bench.drop_files(&files);
    assert!(bench.has("un seul fichier"));
    assert!(bench.fake.steps().is_empty());
}

// RG-263 (nombre par gravité), RG-255
#[test]
fn vulnerabilities_are_listed() {
    let mut bench = Bench::new();
    bench.fake.answer("scan.json", VULNERABLE);
    bench.drop_file("package-lock.json", "{}");
    bench.settle();
    assert!(!bench.detail().contains("CVE-2020-8203"));
    bench.open_result();
    // RG-555
    assert!(bench.has("8 vulnérabilités · 8 corrigeables · scan "));
    bench.click("Tout déplier");
    assert!(bench.detail().contains("CVE-2020-8203"));
    assert!(!bench.has(CLEAN_STATE));
}

// RG-255 : jamais « Aucune vulnérabilité » pour un fichier abîmé.
#[test]
fn a_damaged_file_has_its_own_state() {
    let mut bench = Bench::new();
    bench.fake.answer("scan.json", DAMAGED);
    bench.drop_file("package-lock.json", "{");
    bench.settle();
    assert!(bench.has("Rien à analyser"));
    assert!(!bench.has(CLEAN_STATE));
}

// RG-283 : ni pour un résultat incomplet.
#[test]
fn an_incomplete_result_is_never_clean() {
    let mut bench = Bench::new();
    let messages = include_str!("../test_trivy/pom_no_maven.err");
    bench.fake.answer("scan.err", messages);
    bench.settings().maven_access = MavenAccess::Allow;
    bench.drop_file("pom.xml", POM);
    bench.settle();
    // RG-727 : « Incomplet » à la place des nombres, et combien à côté du fichier.
    assert!(bench.has("Incomplet") && bench.has("1 bibliothèque"));
    assert!(!bench.has(CLEAN_STATE));
}

// RG-639, RG-640 : avec le nombre de lignes, ou sans nombre, et toujours la raison.
#[test]
fn a_skipped_part_is_explained() {
    for (name, content, state, reason) in [
        (
            "requirements.txt",
            "flask\ndjango>=2\n",
            "Incomplet : 2 bibliothèques",
            "versions exactes",
        ),
        ("go.mod", "module a\n\ngo 1.16\n", "Incomplet", "Go 1.17"),
    ] {
        let mut bench = Bench::new();
        bench.drop_file(name, content);
        bench.settle();
        for part in state.split(" : ") {
            assert!(bench.has(part), "{name}: {part}");
        }
        assert!(!bench.has(CLEAN_STATE), "{name}");
        bench.open_result();
        assert!(bench.has(state) && bench.has(reason), "{name}");
        assert!(!bench.has(CLEAN_STATE), "{name}");
    }
}

// RG-285 : la question, « Scanner sans réseau », puis « Autoriser » avec « Ne plus afficher ».
#[test]
fn maven_repositories_need_my_agreement() {
    let mut bench = Bench::new();
    bench.drop_file("pom.xml", POM);
    assert!(bench.has("Contacter les dépôts Maven publics ?"));
    bench.escape();
    assert!(bench.fake.steps().is_empty() && !bench.tool().is_scanning);

    bench.drop_file("pom.xml", POM);
    bench.click("Scanner sans réseau");
    bench.settle();
    assert!(bench.fake.noted("calls").contains("--offline-scan"));
    assert_eq!(bench.settings().maven_access, MavenAccess::Ask);

    bench.fake.forget("calls");
    bench.drop_file("pom.xml", POM);
    bench.harness.get_by_label("Ne plus afficher").click();
    bench.harness.run_steps(3);
    bench.click("Autoriser");
    bench.settle();
    assert_eq!(bench.settings().maven_access, MavenAccess::Allow);
    bench.drop_file("pom.xml", POM);
    bench.settle();
    let calls = bench.fake.noted("calls");
    assert_eq!(calls.lines().count(), 2);
    assert!(!calls.contains("--offline-scan"));
}

// RG-285 : « Ne plus afficher » retient aussi le refus.
#[test]
fn a_refusal_of_maven_can_be_remembered() {
    let mut bench = Bench::new();
    bench.drop_file("pom.xml", POM);
    bench.harness.get_by_label("Ne plus afficher").click();
    bench.harness.run_steps(3);
    bench.click("Scanner sans réseau");
    bench.settle();
    assert_eq!(bench.settings().maven_access, MavenAccess::Never);
}

// RG-253 : les trois tailles, un refus sans téléchargement, puis plus de question.
#[test]
fn the_first_download_needs_my_agreement() {
    let mut bench = Bench::new();
    for base in Base::ALL {
        bench.fake.uninstall(base);
    }
    bench.drop_file("api.jar", "");
    for text in [
        "149 Mo à télécharger, 2 Go sur le disque une fois installée, 2,2 Go",
        "976 Mo à télécharger, 1,6 Go sur le disque une fois installée, 3,5 Go",
        "approximatives",
    ] {
        assert!(bench.has(text), "{text}");
    }
    bench.click("Annuler");
    assert!(bench.fake.steps().is_empty());
    bench.drop_file("api.jar", "");
    bench.click("Télécharger");
    bench.settle();
    assert!(bench.has(CLEAN_STATE));
    bench.drop_file("api.jar", "");
    bench.settle();
    assert_eq!(bench.fake.steps(), ["db", "java-db", "scan", "scan"]);
}

// RG-250, RG-251, RG-256 : l'étape, les Mo et les messages, puis « Annuler ». L'ancien résultat reste.
#[test]
fn a_download_is_visible_and_can_be_cancelled() {
    let mut bench = Bench::new();
    bench.fake.answer("scan.json", VULNERABLE);
    bench.drop_file("package-lock.json", "{}");
    bench.settle();
    bench.fake.install(Base::Vulnerabilities, -2);
    let progress = "2026-12-29T14:02:30Z\tINFO\t[vulndb] Need to update DB\n\
                    80.00 MiB / 149.44 MiB [--->___] 53.53% ? p/s ?";
    bench.fake.answer("db.err", progress);
    bench.fake.answer("db.wait", "");
    bench.drop_file("package-lock.json", "{}");
    bench.wait_until("no progress", |tool| {
        let scan = tool.followed.as_ref().expect("a scan");
        scan.live.progress.snapshot().received.is_some()
    });
    assert!(bench.has("Téléchargement de la base de vulnérabilités · 0:0"));
    assert!(bench.has("80 Mo sur 149,4 Mo (53 %)"));
    // RG-251 : fermé au départ.
    assert!(!bench.shows_messages());
    bench.harness.get_by_label("Messages de Trivy").click();
    bench.harness.run_steps(10);
    assert!(bench.shows_messages());
    assert!(bench.messages().contains("Need to update DB"));
    // RG-249 : pas de second scan.
    let file = bench.fake.project_file("api.jar", "");
    bench.drop_files(&[file]);
    assert!(bench.has("Un scan est déjà en cours"));

    bench.click("Annuler");
    assert!(bench.has("Scan annulé."));
    bench.open_result();
    assert!(bench.has("8 vulnérabilités"));
    bench.harness.state_mut().worker.finish();
    assert!(!bench.fake.folders().temporary.exists());
}

// RG-06, RG-53, RG-257 : la fermeture prévient, puis arrête Trivy.
#[test]
fn closing_during_a_scan_warns_then_stops_trivy() {
    let mut bench = Bench::new();
    assert_eq!(
        bench.harness.state_mut().closing(Language::French),
        Closing::default()
    );
    bench.fake.answer("scan.wait", "");
    bench.drop_file("package-lock.json", "{}");
    bench.fake.wait_for("scan");
    let closing = bench.harness.state_mut().closing(Language::French);
    assert!(!closing.asks);
    assert!(
        closing
            .warning
            .is_some_and(|text| text.contains("scan est en cours"))
    );
    let ctx = bench.harness.ctx.clone();
    assert!(bench.harness.state_mut().close(&ctx, None));
    assert!(!bench.fake.folders().scan.exists());
    assert_eq!(
        bench.harness.state_mut().closing(Language::French),
        Closing::default()
    );
}

// RG-254 : sans réseau, avec une ancienne base puis sans aucune.
#[test]
fn a_failed_update_is_explained() {
    let mut bench = Bench::new();
    bench.fake.install(Base::Vulnerabilities, -2);
    bench.fake.answer("db.err", NO_NETWORK);
    bench.fake.answer("db.exit", "1");
    bench.drop_file("package-lock.json", "{}");
    bench.settle();
    assert!(bench.has("n'a pas pu être mise à jour"));
    assert!(bench.has(CLEAN_STATE));
    bench.fake.uninstall(Base::Vulnerabilities);
    bench.drop_file("package-lock.json", "{}");
    bench.click("Télécharger");
    bench.settle();
    assert!(bench.has("n'a pas pu être téléchargée"));
}

// RG-291, RG-292 : le message, puis le détail de l'espace occupé, ouvert tout seul.
#[test]
fn a_lack_of_space_opens_the_space_panel() {
    let mut bench = Bench::new();
    bench.free.store(5 * GIGABYTE, Ordering::Relaxed);
    bench.drop_file("package-lock.json", "{}");
    bench.settle();
    assert!(bench.has("espace insuffisant sur le disque"));
    assert!(bench.has("5 Go libres sur le disque"));
    assert!(bench.has("Base Java"));
    assert!(bench.fake.steps().is_empty());
}

// RG-286, RG-287, RG-293 : les tailles du disque, l'explication et le nettoyage après confirmation.
#[test]
fn the_space_is_explained_and_can_be_cleaned() {
    let mut bench = Bench::new();
    let folders = bench.fake.folders();
    let big = folders.base(Base::Java).join("trivy-java.db");
    fs::write(&big, vec![0; 3 * 1024 * 1024]).expect("base written");
    bench.harness.state_mut().measure_space();
    bench.harness.run_steps(3);
    assert!(bench.space_label().starts_with("Espace occupé : 3 Mo"));
    bench.open_space();
    assert!(bench.has("100 Go libres sur le disque"));
    assert!(bench.has("Identifie les bibliothèques"));
    let clean = |bench: &mut Bench| {
        let buttons: Vec<_> = bench.harness.get_all_by_label("Nettoyer").collect();
        buttons[1].click();
        bench.harness.run_steps(4);
    };
    clean(&mut bench);
    assert!(bench.has("Supprimer la base Java ?") && bench.has("3 Mo seront libérés"));
    bench.click("Annuler");
    assert!(big.exists());
    bench.open_space();
    clean(&mut bench);
    bench.click("Supprimer");
    bench.wait_until("never cleaned", |tool| tool.cleaning.is_none());
    assert_eq!(bases::read(&folders, Base::Java), None);
    assert!(bases::read(&folders, Base::Vulnerabilities).is_some());
    assert!(!bench.space_label().contains("Mo"));
}

// RG-280 : rien ne se nettoie pendant un scan.
#[test]
fn nothing_is_cleaned_during_a_scan() {
    let mut bench = Bench::new();
    bench.fake.answer("scan.wait", "");
    bench.drop_file("package-lock.json", "{}");
    bench.open_space();
    let mut buttons = bench.harness.get_all_by_label("Nettoyer");
    assert!(buttons.all(|button| button.accesskit_node().is_disabled()));
}

// RG-41
#[test]
fn a_read_only_folder_is_explained() {
    let fake = FakeTrivy::new();
    let file = fake.project_file("package-lock.json", "{}");
    fake.test.set_read_only(true);
    let mut bench = Bench::with(fake, Language::French);
    bench.drop_files(&[file]);
    assert!(bench.has("n'est pas modifiable"));
    assert!(!bench.tool().is_scanning);
}

// RG-258 : les restes d'un arrêt brutal partent au lancement suivant.
#[test]
fn leftovers_are_removed_at_startup() {
    let fake = FakeTrivy::new();
    let folders = fake.folders();
    fs::create_dir_all(folders.temporary.join("trivy-1")).expect("folder created");
    let mut bench = Bench::with(fake, Language::French);
    bench.harness.state_mut().worker.finish();
    assert!(!folders.temporary.exists());
    assert!(bases::read(&folders, Base::Vulnerabilities).is_some());
}

// RG-290, RG-36 : chaque réglage est enregistré, et change la commande du scan suivant.
#[test]
fn settings_change_the_next_scan() {
    let mut bench = Bench::new();
    bench.drop_file("package-lock.json", "{}");
    bench.settle();
    assert!(bench.fake.noted("calls").contains("--include-dev-deps"));
    assert_eq!(bench.harness.state_mut().changed_settings(), None);

    let tool = TrivyTool::new(logger(&bench.fake.test.app_folder()), None);
    let window = WindowBuilder::new().size(720.0, 1900.0);
    let mut page = window.build(tool, |ui, tool: &mut TrivyTool| {
        show_all_settings(ui, tool, Language::French);
    });
    for choice in ["Manuelle", "Jamais"] {
        page.get_by_label(choice).click();
        page.run();
    }
    // RG-290, RG-298 : une ligne pour `package-lock.json`, une pour `gradle.lockfile`.
    for name in [
        "Inclure les dépendances de développement",
        "Inclure les dépendances de test",
    ] {
        page.get_by_role_and_label(Role::Switch, name).click();
        page.run();
    }
    // RG-697
    page.get_by_role(Role::SpinButton).focus();
    page.run();
    page.event(Input::Text("20".to_owned()));
    page.run();
    page.key_press(Key::Enter);
    page.run();
    // RG-309 : « Toutes » les vulnérabilités, même masquées.
    page.get_by_label("Toutes").click();
    page.run();
    let saved = page.state_mut().changed_settings().expect("a change");
    assert_eq!(page.state_mut().changed_settings(), None);
    let tool = bench.harness.state_mut();
    assert_eq!(tool.load_settings(&saved), Ok(()));
    let expected = TrivySettings {
        free_space_gb: 20,
        base_updates: BaseUpdates::ByHand,
        maven_access: MavenAccess::Never,
        dev_dependencies: false,
        gradle_test_dependencies: false,
        proposed_version: FixScope::All,
        ..TrivySettings::default()
    };
    assert_eq!(*tool.settings, expected);

    bench.fake.forget("calls");
    bench.fake.install(Base::Vulnerabilities, -2);
    bench.drop_file("package-lock.json", "{}");
    bench.settle();
    assert_eq!(bench.fake.steps(), ["scan"]);
    assert!(!bench.fake.noted("calls").contains("--include-dev-deps"));
    assert!(bench.has("réglée sur « Manuelle »"));
    // RG-285 : « Jamais » ne pose plus la question.
    bench.drop_file("pom.xml", POM);
    bench.settle();
    assert_eq!(bench.fake.steps(), ["scan", "scan"]);
    // RG-291
    bench.free.store(20 * GIGABYTE, Ordering::Relaxed);
    bench.drop_file("package-lock.json", "{}");
    bench.settle();
    assert!(bench.has("dont 20 Go à préserver"));
}

#[test]
fn unreadable_settings_are_reported() {
    let mut bench = Bench::new();
    let wrong = toml::Value::String("faux".to_owned());
    let tool = bench.harness.state_mut();
    assert_eq!(tool.load_settings(&wrong), Err(InvalidSettings));
}

// Un scan continue quand une autre page est affichée, et son résultat attend mon retour.
#[test]
fn a_scan_goes_on_when_the_tool_is_hidden() {
    let mut bench = Bench::new();
    bench.fake.answer("scan.json", CLEAN);
    bench.fake.answer("scan.wait", "");
    bench.drop_file("package-lock.json", "{}");
    bench.fake.wait_for("scan");
    let ctx = bench.harness.ctx.clone();
    bench.harness.state_mut().hidden(&ctx);
    bench.fake.forget("scan.wait");
    bench.settle();
    assert!(bench.has(CLEAN_STATE));
}

#[test]
fn the_page_exists_in_english() {
    let mut bench = Bench::with(FakeTrivy::new(), Language::English);
    bench.drop_file("package-lock.json", "{}");
    bench.settle();
    assert!(bench.has("No vulnerabilities"));
}

// RG-04, RG-250, RG-286 : à la taille minimale, rien ne sort de la fenêtre ni ne se chevauche, même
// avec un nom de fichier très long, dans les deux langues.
#[test]
fn everything_fits_in_the_smallest_window() {
    let window = Rect::from_min_size(Pos2::ZERO, vec2(852.0, 508.0));
    for language in Language::ALL {
        let mut bench = Bench::with(FakeTrivy::new(), language);
        let texts = Texts::of(language);
        bench.fake.answer("scan.json", VULNERABLE);
        bench.fake.install(Base::Vulnerabilities, -2);
        bench
            .fake
            .answer("db.err", "80.00 MiB / 149.44 MiB [--->___] 53.53% ? p/s ?");
        bench.fake.answer("db.wait", "");
        bench.drop_file(&format!("{}.jar", "nom-tres-long-".repeat(12)), "");
        bench.wait_until("no progress", |tool| {
            let scan = tool.followed.as_ref().expect("a scan");
            scan.live.progress.snapshot().received.is_some()
        });
        let area = |bench: &Bench, text: &str| {
            let mut found = bench.harness.query_all_by_label_contains(text);
            found.next().unwrap_or_else(|| panic!("no {text}")).rect()
        };
        let line = [
            &*texts.downloading_vulnerabilities,
            // Sa parenthèse : l'espace occupé peut aussi contenir 53, selon la longueur d'une date.
            "(53",
            &*texts.common().cancel,
        ];
        let [stage, received, cancel] = line.map(|text| area(&bench, text));
        assert!(stage.width() > 200.0, "{stage:?}");
        assert!(stage.right() < received.left() && received.right() < cancel.left());
        assert!(window.contains_rect(stage) && window.contains_rect(cancel));
        bench.fake.forget("db.wait");
        bench.settle();
        bench.open_result();
        for title in [&texts.critical, &texts.export, &texts.unfold_all] {
            let area = area(&bench, title);
            assert!(window.contains_rect(area), "{title} {area:?}");
        }
        bench.escape();
        bench.open_space();
        for text in [&texts.java_base, &texts.clean_up, &texts.java_base_help] {
            let area = area(&bench, text);
            assert!(window.contains_rect(area), "{text} {area:?}");
        }
    }
}

// RG-295 : depuis un dossier réseau ou WSL, la raison est affichée tout de suite et rien n'est lancé.
#[test]
fn a_network_folder_is_explained_before_any_download() {
    let mut bench = Bench::new();
    bench.fake.uninstall(Base::Vulnerabilities);
    bench.harness.state_mut().is_on_network = true;
    bench.harness.run_steps(3);
    assert!(bench.has("dossier réseau ou WSL"));
    for label in [
        button(icons::FILE, "Fichier…"),
        button(icons::FOLDER, "Dossier…"),
    ] {
        let button = bench.harness.get_by_label(&label);
        assert!(button.accesskit_node().is_disabled());
    }
    let file = bench.fake.project_file("package-lock.json", "{}");
    bench.drop_files(&[file]);
    assert!(bench.tool().searching.is_none() && bench.tool().choice.is_none());
    assert!(bench.fake.steps().is_empty());
}

// RG-296 : la sélection fait défiler les messages dans les deux sens, et garde son début.
#[test]
fn selecting_messages_scrolls_both_ways() {
    let mut bench = Bench::new();
    bench.fake.uninstall(Base::Vulnerabilities);
    let lines = (0..60).map(|line| format!("{line} {}\n", "long ".repeat(60)));
    bench.fake.answer("db.err", &lines.collect::<String>());
    bench.fake.answer("db.exit", "1");
    bench.drop_file("package-lock.json", "{}");
    bench.click("Télécharger");
    bench.settle();
    bench.harness.get_by_label("Messages de Trivy").click();
    bench.harness.run_steps(10);
    let area = |bench: &Bench| {
        let field = bench.harness.get_by_role(Role::MultilineTextInput);
        field.rect()
    };
    let selected = |bench: &Bench| {
        let state = TextEdit::load_state(&bench.harness.ctx, trivy_messages::id());
        let range = state.and_then(|state| state.cursor.char_range());
        range.map_or(0..0, |range| {
            let range = range.as_sorted_char_range();
            range.start.0..range.end.0
        })
    };
    // Pas de retour à la ligne : le texte est plus large que la fenêtre.
    let start = area(&bench);
    assert!(start.width() > 852.0, "{start:?}");
    let length = bench.messages().chars().count();

    // Depuis la fin, vers le haut : le début de la sélection sort de l'écran.
    let title = bench.harness.get_by_label("Messages de Trivy").rect();
    let from = pos2(title.left() + 60.0, title.bottom() + 120.0);
    bench.harness.drag_at(from);
    bench.harness.run_steps(2);
    bench.harness.hover_at(pos2(from.x, title.top()));
    bench.harness.run_steps(200);
    assert!(
        area(&bench).top() > start.top() + 300.0,
        "{:?}",
        area(&bench)
    );
    assert_eq!(selected(&bench).start, 0);
    // Puis vers la droite, et en bas : jusqu'au dernier caractère.
    bench.harness.hover_at(pos2(900.0, 700.0));
    bench.harness.run_steps(300);
    assert!(
        area(&bench).left() < start.left() - 300.0,
        "{:?}",
        area(&bench)
    );
    let end = selected(&bench);
    assert_eq!(end.end, length);
    assert!(end.start > 0 && end.start < length, "{end:?}");
    bench.harness.drop_at(pos2(900.0, 700.0));
    bench.harness.run_steps(3);
    assert_eq!(selected(&bench), end);
}
