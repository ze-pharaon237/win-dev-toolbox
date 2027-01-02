//! Les fenêtres d'une sauvegarde et d'une restauration (RG-769 à RG-775), avec de fausses fenêtres de Windows.

use std::{
    fs,
    sync::{Mutex, PoisonError},
    time::{Duration, Instant},
};

use eframe::egui::{Event as Input, Key, Ui, accesskit::Role, vec2};
use egui_kittest::{
    Harness,
    kittest::{NodeT as _, Queryable as _},
};

use super::*;
use crate::{
    core::backup::backup_test::{owners, put, sealed},
    system::{
        folder::AppFolder,
        windows_identity::{AppWindow, Method, Obstacle, Verification},
    },
    test_bench::{TestFolder, logger, pointer},
    tools::Tool,
    ui::{style, theme},
};

const MARKER: &str = "faux-texte-repere";

/// Les réponses choisies par le test, et ce qui a été demandé.
#[derive(Default)]
pub struct FakeDesktop {
    pub target: Mutex<Option<PathBuf>>,
    /// Dans l'ordre : Windows Hello, puis le mot de passe.
    answers: [Option<Verification>; 2],
    asked: Mutex<Vec<&'static str>>,
}

impl FakeDesktop {
    fn note(&self, asked: &'static str) {
        let mut all = self.asked.lock().unwrap_or_else(PoisonError::into_inner);
        all.push(asked);
    }

    fn target(&self) -> Option<PathBuf> {
        let target = self.target.lock();
        target.unwrap_or_else(PoisonError::into_inner).clone()
    }
}

impl Desktop for FakeDesktop {
    fn pick_target(&self, _kind: &str, proposed: &str) -> Option<PathBuf> {
        self.note("target");
        let today = chrono::Local::now().format("%Y-%m-%d").to_string();
        // RG-772
        assert!(proposed.contains(&today) && proposed.ends_with(".ngbbackup"));
        self.target()
    }
    fn pick_backup(&self, _kind: &str) -> Option<PathBuf> {
        self.note("backup");
        self.target()
    }
    fn ask(&self, method: Method, _window: AppWindow, _message: &str) -> Verification {
        self.note(match method {
            Method::Hello => "hello",
            Method::Password => "password",
        });
        self.answers[method as usize].unwrap_or(Verification::Accepted)
    }
    fn is_available(&self, method: Method) -> bool {
        !matches!(
            self.answers[method as usize],
            Some(Verification::Impossible(_))
        )
    }
}

/// Pour un test de toute l'appli : l'emplacement choisi est toujours celui-ci.
pub fn with_target(app: &AppFolder, tools: &[Box<dyn Tool>], target: PathBuf) -> DataWindows {
    let desktop = FakeDesktop {
        target: Mutex::new(Some(target)),
        ..FakeDesktop::default()
    };
    let owners = tools.iter().filter_map(|tool| tool.kept_files()).collect();
    let root = app.root().expect("a folder");
    DataWindows::with_desktop(root, owners, logger(app), Arc::new(desktop))
}

struct Shown {
    windows: DataWindows,
    wanted: Vec<Wanted>,
    language: Language,
}

struct Bench {
    folder: TestFolder,
    out: TestFolder,
    desktop: Arc<FakeDesktop>,
    harness: Harness<'static, Shown>,
}

impl Bench {
    /// `method` : ce que demandent les contenus chiffrés.
    fn new(method: Option<Method>, answers: [Option<Verification>; 2]) -> Self {
        let (folder, out) = (TestFolder::new(), TestFolder::new());
        let desktop = Arc::new(FakeDesktop {
            target: Mutex::new(Some(out.path().join("a.ngbbackup"))),
            answers,
            ..FakeDesktop::default()
        });
        let windows = DataWindows::with_desktop(
            folder.path(),
            owners(method),
            logger(&folder.app_folder()),
            Arc::clone(&desktop) as Arc<dyn Desktop>,
        );
        let show = |ui: &mut Ui, shown: &mut Shown| {
            let wanted = shown.windows.show(ui.ctx(), shown.language);
            shown.wanted.extend(wanted);
        };
        let shown = Shown {
            windows,
            wanted: Vec::new(),
            language: Language::French,
        };
        let harness = Harness::builder()
            .with_size(vec2(900.0, 600.0))
            .with_context_setup(|ctx| {
                style::install(ctx);
                theme::install(ctx);
            })
            .build_ui_state(show, shown);
        Self {
            folder,
            out,
            desktop,
            harness,
        }
    }

    fn back_up(&mut self) {
        let ctx = self.harness.ctx.clone();
        self.harness.state_mut().windows.back_up(&ctx, true);
    }

    fn restore(&mut self) {
        let ctx = self.harness.ctx.clone();
        let windows = &mut self.harness.state_mut().windows;
        windows.restore(&ctx, Language::French);
    }

    fn wait_for(&mut self, text: &str) {
        let start = Instant::now();
        while self.harness.query_by_label(text).is_none() {
            assert!(start.elapsed() < Duration::from_secs(20), "{text}");
            std::thread::sleep(Duration::from_millis(5));
            self.harness.step();
        }
        // La fenêtre trouve sa place à l'image suivante.
        self.harness.run_steps(2);
    }

    fn click(&mut self, text: &str) {
        self.harness.get_by_label(text).click();
        self.harness.run_steps(2);
    }

    /// Le nom écrit au-dessus du champ est aussi le sien.
    fn type_in(&mut self, field: &str, text: &str) {
        let field = (Role::PasswordInput, field);
        self.harness.get_by_role_and_label(field.0, field.1).click();
        self.harness.run_steps(2);
        for letter in text.chars() {
            self.harness.event(Input::Text(letter.to_string()));
            self.harness.step();
        }
        // Le bouton suit le champ à l'image suivante.
        self.harness.step();
    }

    fn type_passwords(&mut self, first: &str, second: &str) {
        self.type_in("Mot de passe de la sauvegarde", first);
        self.type_in("Confirmer le mot de passe", second);
    }

    fn is_disabled(&self, button: &str) -> bool {
        let button = self.harness.get_by_label(button);
        button.accesskit_node().is_disabled()
    }

    fn asked(&self) -> Vec<&'static str> {
        let asked = self.desktop.asked.lock();
        asked.unwrap_or_else(PoisonError::into_inner).clone()
    }

    fn put(&self, name: &str, text: &str) {
        put(self.folder.path(), name, text);
    }
}

fn is_idle(bench: &Bench) -> bool {
    matches!(bench.harness.state().windows.step, Step::Idle)
}

// RG-769, RG-773, RG-774 : sans contenu chiffré, aucun mot de passe n'est demandé.
#[test]
fn ordinary_data_is_backed_up_then_restored() {
    let mut bench = Bench::new(None, [None; 2]);
    bench.put("session/fake/1.txt", "avant");
    bench.back_up();
    bench.wait_for("Protéger avec un mot de passe");
    bench.click("Sauvegarder…");
    bench.wait_for("Sauvegarde terminée");
    bench.click("Fermer");
    assert!(is_idle(&bench));
    assert_eq!(bench.asked(), ["target"]);

    bench.put("session/fake/1.txt", "après");
    bench.restore();
    bench.wait_for("Remplacer toutes les données actuelles ?");
    let version = env!("CARGO_PKG_VERSION");
    let about = format!("version {version}, 1 note.");
    bench.harness.get_by_label_contains(&about);
    bench.click("Annuler");
    assert!(is_idle(&bench) && bench.harness.state().wanted.is_empty());

    bench.restore();
    bench.wait_for("Remplacer toutes les données actuelles ?");
    bench.click("Restaurer");
    assert_eq!(bench.harness.state().wanted, [Wanted::Restore]);
    let ctx = bench.harness.ctx.clone();
    bench.harness.state_mut().windows.prepare(&ctx);
    while bench.harness.state().wanted.len() == 1 {
        bench.harness.step();
    }
    assert_eq!(bench.harness.state().wanted[1], Wanted::Restart);
    let note = bench.folder.path().join("session/fake/1.txt");
    assert_eq!(fs::read_to_string(&note).expect("a file"), "après");
    assert_eq!(
        restore::finish(bench.folder.path()),
        restore::Ending::Restored
    );
    assert_eq!(fs::read_to_string(&note).expect("a file"), "avant");
}

// RG-769, RG-770 : obligatoire, et tapé deux fois. RG-773 : un mot de passe faux est redemandé.
#[test]
fn encrypted_content_asks_for_a_password() {
    let mut bench = Bench::new(None, [None; 2]);
    bench.put("session/fake/1.sealed", &sealed(MARKER));
    bench.back_up();
    bench.wait_for("Garder le chiffrement");
    let protect = bench
        .harness
        .query_by_label("Protéger avec un mot de passe");
    assert!(protect.is_none() && bench.is_disabled("Sauvegarder…"));
    bench.type_passwords("faux", "fau");
    assert!(bench.is_disabled("Sauvegarder…"));
    bench.type_in("Confirmer le mot de passe", "x");
    assert!(!bench.is_disabled("Sauvegarder…"));
    bench.click("Sauvegarder…");
    bench.wait_for("Sauvegarde terminée");
    bench.click("Fermer");

    bench.restore();
    bench.wait_for("Ouvrir la sauvegarde");
    // Le champ a déjà le clavier, et Entrée valide.
    bench.harness.event(Input::Text("autre".to_owned()));
    bench.harness.step();
    bench.harness.key_press(Key::Enter);
    bench.wait_for("Le mot de passe est incorrect.");
    bench.harness.event(Input::Text("faux".to_owned()));
    bench.harness.step();
    bench.click("Continuer");
    bench.wait_for("Remplacer toutes les données actuelles ?");
}

// RG-771, RG-764 : demandée une fois, avant l'emplacement. Refusée, rien n'est créé.
#[test]
fn protected_notes_ask_for_my_identity_once() {
    let impossible = Some(Verification::Impossible(Obstacle::Absent));
    let cancelled = Some(Verification::Cancelled);
    let cases: [(_, &[&str], Option<&str>); 5] = [
        (
            [None, None],
            &["hello", "target"],
            Some("Sauvegarde terminée"),
        ),
        ([cancelled, None], &["hello"], None),
        (
            [Some(Verification::TooManyTries), None],
            &["hello"],
            Some("Sauvegarde impossible"),
        ),
        (
            [impossible, None],
            &["hello", "password", "target"],
            Some("Sauvegarde terminée"),
        ),
        (
            [impossible, impossible],
            &["hello"],
            Some("Sauvegarde impossible"),
        ),
    ];
    for (answers, asked, end) in cases {
        let mut bench = Bench::new(Some(Method::Hello), answers);
        bench.put("session/fake/1.sealed", &sealed(MARKER));
        bench.put("session/fake/2.sealed", &sealed(MARKER));
        bench.back_up();
        bench.wait_for("Garder le chiffrement");
        bench.type_passwords("faux", "faux");
        bench.click("Sauvegarder…");
        match end {
            Some(end) => bench.wait_for(end),
            None => {
                while !is_idle(&bench) {
                    bench.harness.step();
                }
            }
        }
        assert_eq!(bench.asked(), asked);
        let is_done = end == Some("Sauvegarde terminée");
        assert_eq!(bench.out.names().len(), usize::from(is_done), "{asked:?}");
    }
}

// RG-774 : « Sauvegarder d'abord », puis la confirmation revient, même si j'y renonce.
#[test]
fn a_backup_can_come_first() {
    let mut bench = Bench::new(None, [None; 2]);
    bench.put("session/fake/1.txt", "a");
    bench.back_up();
    bench.wait_for("Sauvegarder…");
    bench.click("Sauvegarder…");
    bench.wait_for("Sauvegarde terminée");
    bench.click("Fermer");
    bench.restore();
    bench.wait_for("Sauvegarder d'abord…");
    bench.click("Sauvegarder d'abord…");
    assert_eq!(bench.harness.state().wanted, [Wanted::BackUp]);
    bench.back_up();
    bench.wait_for("Protéger avec un mot de passe");
    bench.click("Annuler");
    bench.wait_for("Remplacer toutes les données actuelles ?");
}

// RG-773 : la raison est affichée, et rien ne change.
#[test]
fn a_refused_backup_says_why() {
    let mut bench = Bench::new(None, [None; 2]);
    let target = bench.desktop.target().expect("a place");
    fs::write(target, "autre chose").expect("written");
    bench.restore();
    bench.wait_for("Ce fichier n'est pas une sauvegarde de l'application.");
    bench
        .harness
        .get_by_label("Les données actuelles n'ont pas changé.");
    bench.click("Fermer");
    assert!(is_idle(&bench));
}

// RG-775 : l'appli reste ouverte. La restauration préparée est oubliée.
#[test]
fn staying_open_forgets_the_restoration() {
    let mut bench = Bench::new(None, [None; 2]);
    let root = bench.folder.path().to_owned();
    put(&root, ".restore/ready.json", "{}");
    let windows = &mut bench.harness.state_mut().windows;
    windows.step = Step::Leaving;
    windows.stay();
    windows.worker.finish();
    assert!(is_idle(&bench) && !root.join(restore::FOLDER).exists());
}

// RG-767
#[test]
fn nothing_is_backed_up_if_something_is_not_saved() {
    let mut bench = Bench::new(None, [None; 2]);
    let ctx = bench.harness.ctx.clone();
    bench.harness.state_mut().windows.back_up(&ctx, false);
    bench.wait_for("Sauvegarde impossible");
    assert!(bench.asked().is_empty());
}

// RG-695, RG-739 : à la taille minimale, chaque fenêtre tient en entier, dans les deux langues.
#[test]
fn every_window_fits_in_the_smallest_app() {
    let folder = TestFolder::new();
    put(folder.path(), "session/fake/1.sealed", &sealed(MARKER));
    put(folder.path(), "session/fake/2.sealed", &sealed(MARKER));
    let survey = || {
        let cancel = crate::core::worker::Cancel::default();
        let found = crate::core::backup::survey(folder.path(), &owners(None), &cancel);
        found.unwrap_or_else(|_| panic!("a survey"))
    };
    let long = format!("C:\\{}", "dossier\\".repeat(30));
    let about = crate::core::backup::backup_test::about();
    let checked = || Checked {
        path: PathBuf::new(),
        password: None,
        about,
        notes: 128,
    };
    let steps: [&dyn Fn() -> Step; 9] = [
        &|| Step::Choosing(BackupForm::new(survey())),
        &|| Step::Password(PasswordForm::new(PathBuf::new(), true)),
        &|| Step::Confirming(checked()),
        &|| Step::Working(Work::Restoring),
        &|| Step::Finished(End::BackedUp(PathBuf::from(&long))),
        &|| Step::Finished(End::BackupFailed(Failure::NeedsPassword)),
        &|| Step::Finished(End::NotIdentified),
        &|| Step::Finished(End::NotSaved),
        &|| Step::Finished(End::RestoreFailed(Failure::Newer)),
    ];
    for language in Language::ALL {
        for (index, step) in steps.iter().enumerate() {
            let mut bench = Bench::new(None, [None; 2]);
            let state = bench.harness.state_mut();
            (state.language, state.windows.step) = (language, step());
            bench.harness.run_steps(4);
            let mut places = Vec::new();
            for role in [
                Role::Label,
                Role::Button,
                Role::RadioButton,
                Role::PasswordInput,
            ] {
                for node in bench.harness.query_all_by_role(role) {
                    places.push(node.rect());
                }
            }
            assert!(places.len() >= 2, "{index}");
            let window = bench.harness.ctx.content_rect();
            for (number, place) in places.iter().enumerate() {
                assert!(
                    window.contains_rect(*place),
                    "{language:?} {index} {place:?}"
                );
                for other in &places[number + 1..] {
                    let common = place.intersect(*other);
                    let is_over = common.width() > 1.0 && common.height() > 1.0;
                    assert!(!is_over, "{language:?} {index} {place:?} {other:?}");
                }
            }
            if index != 3 {
                let missed = pointer::without_a_hand(&mut bench.harness);
                assert!(missed.is_empty(), "{index}: {missed:?}");
            }
        }
    }
}
