//! La question à la fermeture, vue de l'appli (RG-102, RG-103, RG-53, RG-161), avec de faux outils.

use std::{cell::RefCell, fs, rc::Rc, time::Duration};

use eframe::egui::{Event as Input, Key, ViewportEvent, ViewportId, accesskit::Role};
use egui_kittest::{Harness, kittest::Queryable};

use super::{
    app_test::{click, click_tab, open_section, open_with_tools},
    *,
};
use crate::{
    core::{
        tool_settings::InvalidSettings,
        updates::{
            State,
            updates_test::{DIGEST, FakeUpdater, version},
        },
    },
    system::folder::SETTINGS_FILE,
    test_bench::TestFolder,
    tools::{self, Closing},
};

const TITLE: &str = "Conserver ce contenu pour la prochaine ouverture ?";

/// Ce que le test règle, et ce que l'appli a demandé.
#[derive(Default)]
struct Script {
    closing: Closing,
    /// RG-161 : le disque refuse d'enregistrer.
    is_stuck: bool,
    answers: Vec<Option<Answer>>,
    /// RG-457
    saves: Option<bool>,
    /// Le réglage lu, et celui à enregistrer.
    loaded: Option<toml::Value>,
    changed: Option<toml::Value>,
}

struct AskingTool(Rc<RefCell<Script>>);

impl Tool for AskingTool {
    fn icon(&self) -> &'static str {
        egui_phosphor::regular::KEY
    }
    fn name(&self, _language: Language) -> &str {
        "Bloc-notes"
    }
    fn description(&self, _language: Language) -> &str {
        ""
    }
    fn ui(&mut self, _ui: &mut egui::Ui, _language: Language) {}
    fn settings_name(&self) -> Option<&'static str> {
        Some("notes")
    }
    fn load_settings(&mut self, values: &toml::Value) -> Result<(), InvalidSettings> {
        self.0.borrow_mut().loaded = Some(values.clone());
        values.as_table().map(|_| ()).ok_or(InvalidSettings)
    }
    fn show_settings(&mut self, ui: &mut egui::Ui, _tab: usize, _language: Language) {
        ui.weak("réglage du bloc-notes");
    }
    fn changed_settings(&mut self) -> Option<toml::Value> {
        self.0.borrow_mut().changed.take()
    }
    fn closing(&mut self, _language: Language) -> Closing {
        self.0.borrow().closing.clone()
    }
    fn answer_unsaved(&mut self, saves: bool) {
        self.0.borrow_mut().saves = Some(saves);
    }
    fn close(&mut self, _ctx: &egui::Context, answer: Option<Answer>) -> bool {
        let mut script = self.0.borrow_mut();
        script.answers.push(answer);
        !script.is_stuck
    }
}

/// Un outil où ceci n'est pas enregistré.
pub fn unsaved_tool(name: &str) -> Box<dyn Tool> {
    let script = Script {
        closing: Closing {
            unsaved: vec![name.to_owned()],
            ..Closing::default()
        },
        ..Script::default()
    };
    Box::new(AskingTool(Rc::new(RefCell::new(script))))
}

struct Bench {
    script: Rc<RefCell<Script>>,
    program: Arc<FakeUpdater>,
    harness: Harness<'static, App>,
}

impl Bench {
    fn new(folder: &TestFolder, closing: Closing) -> Self {
        let script = Rc::new(RefCell::new(Script {
            closing,
            ..Script::default()
        }));
        let program = FakeUpdater::answering([
            Reply::Available(version("9.9.9")),
            Reply::Ready(version("9.9.9"), DIGEST),
            Reply::Ready(version("9.9.9"), DIGEST),
        ]);
        let tool = Box::new(AskingTool(Rc::clone(&script)));
        let harness = open_with_tools(
            folder.app_folder(),
            |_| vec![tool as Box<dyn Tool>],
            900.0,
            Arc::clone(&program),
        );
        Self {
            script,
            program,
            harness,
        }
    }

    /// `Alt` + `F4` ou la croix : rend vrai si l'appli laisse la fenêtre se fermer.
    fn ask_to_close(&mut self) -> bool {
        let input = self.harness.input_mut();
        let viewport = input.viewports.entry(ViewportId::ROOT).or_default();
        viewport.events.push(ViewportEvent::Close);
        self.harness.step();
        let is_open = self.commands().contains(&ViewportCommand::CancelClose);
        self.harness.run();
        !is_open
    }

    fn commands(&self) -> Vec<ViewportCommand> {
        let output = self.harness.output();
        output.viewport_output[&ViewportId::ROOT].commands.clone()
    }

    /// Clique, et rend vrai si la fenêtre reçoit l'ordre de se fermer.
    fn answer(&mut self, label: &str) -> bool {
        self.harness.get_by_label(label).click();
        let mut has_closed = false;
        for _ in 0..4 {
            self.harness.step();
            has_closed |= self.commands().contains(&ViewportCommand::Close);
        }
        has_closed
    }

    fn installs(&self) -> usize {
        let calls = self.program.calls();
        let install = format!("install {DIGEST}");
        calls.iter().filter(|call| **call == install).count()
    }

    fn is_asking(&self) -> bool {
        self.harness.query_by_label(TITLE).is_some()
    }
}

fn asking() -> Closing {
    Closing {
        asks: true,
        ..Closing::default()
    }
}

// RG-06, RG-121 : rien à garder ni à perdre, aucune question.
#[test]
fn an_empty_app_closes_at_once() {
    let folder = TestFolder::new();
    let mut bench = Bench::new(&folder, Closing::default());
    assert!(bench.ask_to_close());
    assert!(!bench.is_asking());
    assert_eq!(bench.script.borrow().answers, [None]);
}

// RG-102, RG-103 : les réponses arrivent à l'outil, et la fenêtre se ferme ensuite.
#[test]
fn my_answer_reaches_the_tools() {
    for (label, keeps) in [("Conserver", true), ("Ne pas conserver", false)] {
        for is_remembered in [false, true] {
            let folder = TestFolder::new();
            let mut bench = Bench::new(&folder, asking());
            assert!(!bench.ask_to_close());
            assert!(bench.is_asking());
            bench
                .harness
                .get_by_label("Contenu non épinglé dans : Bloc-notes");
            // Demander encore ne pose pas la question deux fois.
            assert!(!bench.ask_to_close());
            if is_remembered {
                click(&mut bench.harness, "Ne plus demander");
            }
            assert!(bench.script.borrow().answers.is_empty());
            assert!(bench.answer(label));
            let expected = Answer {
                keeps,
                is_remembered,
            };
            assert_eq!(bench.script.borrow().answers, [Some(expected)]);
            assert!(bench.ask_to_close());
            assert_eq!(bench.script.borrow().answers.len(), 1);
        }
    }
}

// RG-102 : « Annuler » et Échap laissent tout comme avant.
#[test]
fn cancelling_keeps_the_app_open() {
    let folder = TestFolder::new();
    let mut bench = Bench::new(&folder, asking());
    assert!(!bench.ask_to_close());
    assert!(!bench.answer("Annuler"));
    assert!(!bench.is_asking());
    assert!(!bench.ask_to_close());
    bench.harness.key_press(Key::Escape);
    bench.harness.run();
    assert!(!bench.is_asking());
    assert!(bench.script.borrow().answers.is_empty());
    assert!(!bench.ask_to_close());
    assert!(bench.is_asking());
}

// RG-140 : un avertissement seul propose de fermer. Avec la question, une seule fenêtre.
#[test]
fn a_loss_is_announced_in_the_same_window() {
    let warning = Some("Une clé sera perdue.".to_owned());
    for asks in [false, true] {
        let folder = TestFolder::new();
        let warning = warning.clone();
        let mut bench = Bench::new(
            &folder,
            Closing {
                asks,
                warning,
                ..Closing::default()
            },
        );
        assert!(!bench.ask_to_close());
        bench.harness.get_by_label("Une clé sera perdue.");
        assert_eq!(bench.is_asking(), asks);
        if asks {
            assert!(bench.answer("Conserver"));
        } else {
            // La barre de titre a aussi un bouton « Fermer », dessiné avant.
            let buttons = bench.harness.get_all_by_label("Fermer");
            buttons.last().expect("button of the window").click();
            bench.harness.run();
            assert_eq!(bench.script.borrow().answers, [None]);
        }
    }
}

// RG-161 : l'appli reste ouverte tant qu'un contenu à garder n'est pas en sûreté.
#[test]
fn the_app_stays_open_when_saving_fails() {
    let folder = TestFolder::new();
    for closing in [Closing::default(), asking()] {
        let asks = closing.asks;
        let mut bench = Bench::new(&folder, closing);
        bench.script.borrow_mut().is_stuck = true;
        for _ in 0..2 {
            assert!(!bench.ask_to_close());
            if asks {
                assert!(!bench.answer("Conserver"));
            }
            bench.harness.run();
            bench
                .harness
                .get_by_label_contains("L'application reste ouverte");
        }
        bench.script.borrow_mut().is_stuck = false;
        assert_eq!(bench.ask_to_close(), !asks);
    }
}

fn wait_for(bench: &mut Bench, wanted: impl Fn(&App) -> bool) {
    for _ in 0..500 {
        bench.harness.step();
        if wanted(bench.harness.state()) {
            return;
        }
        thread::sleep(Duration::from_millis(5));
    }
    panic!("nothing happened");
}

// RG-53, RG-750 : installer une mise à jour pose la même question. « Annuler » garde le fichier téléchargé.
#[test]
fn an_update_asks_the_same_question() {
    let folder = TestFolder::new();
    let mut bench = Bench::new(&folder, asking());
    open_section(&mut bench.harness, "À propos");
    click(&mut bench.harness, "Rechercher maintenant");
    let is_available = |app: &App| matches!(app.updates.state(), State::Available(_));
    wait_for(&mut bench, is_available);
    bench.harness.run();
    for (is_accepted, button) in [(false, "Télécharger et installer"), (true, "Installer")] {
        click(&mut bench.harness, button);
        wait_for(&mut bench, |app| app.question.is_some());
        bench.harness.run();
        assert!(bench.is_asking());
        assert_eq!(bench.installs(), 0);
        if is_accepted {
            assert!(bench.answer("Conserver"));
        } else {
            assert!(!bench.answer("Annuler"));
            let state = bench.harness.state().updates.state();
            assert!(matches!(state, State::Ready(..)));
        }
    }
    assert_eq!(bench.installs(), 1);
}

// ADR 0014, RG-37 : l'outil lit et enregistre sa section. Illisible, le fichier est mis de côté.
#[test]
fn a_tool_has_its_own_settings() {
    let folder = TestFolder::new();
    let mut bench = Bench::new(&folder, Closing::default());
    assert_eq!(bench.script.borrow().loaded, None);
    open_section(&mut bench.harness, "Bloc-notes");
    bench.harness.get_by_label("réglage du bloc-notes");
    let section: toml::Value = toml::from_str("size = 12").expect("valid section");
    bench.script.borrow_mut().changed = Some(section.clone());
    bench.harness.run();
    let path = folder.path().join(SETTINGS_FILE);
    let saved = fs::read_to_string(&path).expect("settings");
    assert!(
        saved.contains("[notes]") || saved.contains("[tools.notes]"),
        "{saved}"
    );
    drop(bench);

    let bench = Bench::new(&folder, Closing::default());
    assert_eq!(bench.script.borrow().loaded, Some(section));
    assert!(bench.harness.state().notices.is_empty());
    drop(bench);

    let damaged = saved
        .replace("[tools.notes]\nsize = 12", "[tools]\nnotes = 12")
        .replace("[notes]\nsize = 12", "notes = 12");
    assert_ne!(damaged, saved);
    fs::write(&path, damaged).expect("damaged settings");
    let bench = Bench::new(&folder, Closing::default());
    assert_eq!(bench.harness.state().notices, [Notice::SettingsSetAside]);
}

// F-35, RG-102 : le vrai outil, de la saisie à la réouverture.
#[test]
fn the_jwt_tool_asks_and_keeps_its_pages() {
    let folder = TestFolder::new();
    let open = || {
        let app_folder = folder.app_folder();
        let tools = |logger: &Arc<Logger>| tools::all(logger, &app_folder);
        open_with_tools(folder.app_folder(), tools, 900.0, Arc::default())
    };
    let mut harness = open();
    open_section(&mut harness, "JWT");
    harness.get_by_role_and_label(Role::Switch, "Historique des tokens");
    click_tab(&mut harness, "JWT");
    let mut fields = harness.get_all_by_role(Role::MultilineTextInput);
    fields.next().expect("token field").focus();
    drop(fields);
    harness.run();
    harness.event(Input::Paste("fake.token.text".to_owned()));
    // RG-502 : la carte du token s'agrandit pour son message, en quelques images de plus.
    harness.run_steps(6);
    harness.run();
    let mut bench = Bench {
        script: Rc::default(),
        program: Arc::default(),
        harness,
    };
    // Depuis l'accueil aussi : la page est fermée, mais elle existe.
    click(&mut bench.harness, "Accueil");
    assert!(!bench.ask_to_close());
    bench.harness.get_by_label("Contenu non épinglé dans : JWT");
    click(&mut bench.harness, "Ne plus demander");
    assert!(bench.answer("Conserver"));
    let settings = fs::read_to_string(folder.path().join(SETTINGS_FILE)).expect("settings");
    assert!(settings.contains("on_close = \"keep\""), "{settings}");
    assert!(!settings.contains("fake.token"));
    drop(bench);

    let mut harness = open();
    click_tab(&mut harness, "JWT");
    let is_there = harness
        .get_all_by_role(Role::MultilineTextInput)
        .any(|field| field.value().as_deref() == Some("fake.token.text"));
    assert!(is_there);
}

// RG-04 : les réglages des vrais outils tiennent à la taille minimale, dans les deux langues.
#[test]
fn the_settings_of_the_tools_fit_at_minimum_size() {
    let folder = TestFolder::new();
    let app_folder = folder.app_folder();
    let tools = |logger: &Arc<Logger>| tools::all(logger, &app_folder);
    let mut harness = open_with_tools(folder.app_folder(), tools, 900.0, Arc::default());
    let count = harness.state().tools.len();
    for language in Language::ALL {
        for index in 0..count {
            let app = harness.state_mut();
            app.store.values.language = Some(language);
            app.view = View::Settings;
            app.section = Section::Tool(index);
            harness.run();
            let mut places: Vec<egui::Rect> = Vec::new();
            for role in [Role::Label, Role::Button, Role::ComboBox] {
                for node in harness.query_all_by_role(role) {
                    let rect = node.rect();
                    assert!(
                        rect.left() >= 0.0 && rect.right() <= 900.0,
                        "{language:?} {index} {rect:?}"
                    );
                    for other in &places {
                        let overlap = rect.intersect(*other);
                        let is_apart = overlap.width() <= 0.5 || overlap.height() <= 0.5;
                        assert!(is_apart, "{language:?} {index} {rect:?} {other:?}");
                    }
                    places.push(rect);
                }
            }
            // Le premier onglet seulement : `app_pointer_test.rs` les parcourt tous.
            assert!(places.len() > 10, "{index}");
        }
    }
}

// RG-457 : enregistrer ou non d'abord, puis la question des autres outils. « Annuler » arrête tout.
#[test]
fn unsaved_notes_are_asked_about_first() {
    const UNSAVED: &str = "Enregistrer les changements ?";
    for asks in [false, true] {
        for (label, saves) in [("Enregistrer", true), ("Ne pas enregistrer", false)] {
            let folder = TestFolder::new();
            let closing = Closing {
                asks,
                warning: None,
                unsaved: vec!["Note 1".to_owned(), "a.md".to_owned()],
            };
            let mut bench = Bench::new(&folder, closing);
            assert!(!bench.ask_to_close());
            bench.harness.get_by_label(UNSAVED);
            bench.harness.get_by_label("a.md");
            assert!(!bench.is_asking());
            assert!(!bench.answer("Annuler"));
            assert!(bench.script.borrow().saves.is_none());

            assert!(!bench.ask_to_close());
            assert_eq!(bench.answer(label), !asks);
            assert_eq!(bench.script.borrow().saves, Some(saves));
            assert!(bench.harness.query_by_label(UNSAVED).is_none());
            assert_eq!(bench.is_asking(), asks);
            if asks {
                assert!(bench.script.borrow().answers.is_empty());
                assert!(bench.answer("Conserver"));
            }
            assert_eq!(bench.script.borrow().answers.len(), 1);
        }
    }
}
