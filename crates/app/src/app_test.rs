use std::{cell::Cell, fs, rc::Rc};

use eframe::egui::{
    Key, ResizeDirection, ViewportCommand, ViewportId, accesskit::Role, accesskit::Toggled, pos2,
    vec2,
};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};

use update_protocol::Version;

use super::*;
use crate::{
    core::updates::{State, updates_test::FakeUpdater},
    system::folder::{CACHE, SETTINGS_FILE},
    test_bench::TestFolder,
};

/// Faux outil : un champ de texte, et des textes différents dans chaque langue.
struct FakeTool {
    names: [&'static str; 2],
    content: String,
}

impl Tool for FakeTool {
    fn icon(&self) -> &'static str {
        egui_phosphor::regular::KEY
    }
    fn name(&self, language: Language) -> &str {
        match language {
            Language::French => self.names[0],
            Language::English => self.names[1],
        }
    }
    fn description(&self, _language: Language) -> &str {
        "Description assez longue pour tenir sur plusieurs lignes de la carte"
    }
    fn ui(&mut self, ui: &mut egui::Ui, _language: Language) {
        let label = ui.label("Champ");
        ui.text_edit_singleline(&mut self.content)
            .labelled_by(label.id);
    }
}

pub fn fake_tools(count: usize) -> Vec<Box<dyn Tool>> {
    const NAMES: [[&str; 2]; 6] = [
        ["Exemple", "Sample"],
        ["Autre", "Other"],
        ["Outil 3", "Tool 3"],
        ["Outil 4", "Tool 4"],
        ["Outil 5", "Tool 5"],
        ["Outil 6", "Tool 6"],
    ];
    let mut tools: Vec<Box<dyn Tool>> = Vec::new();
    for names in NAMES.into_iter().take(count) {
        tools.push(Box::new(FakeTool {
            names,
            content: String::new(),
        }));
    }
    tools
}

/// L'appli à la taille minimale (RG-04), en français. Sans dossier : rien n'est écrit.
fn harness(tool_count: usize) -> Harness<'static, App> {
    harness_with_width(tool_count, 900.0)
}

fn harness_with_width(tool_count: usize, width: f32) -> Harness<'static, App> {
    let mut harness = open(AppFolder::new(None), tool_count, width);
    // Le bandeau du dossier non modifiable a ses propres tests.
    harness.state_mut().notices.clear();
    harness.run();
    harness
}

/// Ouvre l'appli comme `main`, avec les réglages de ce dossier.
pub fn open(folder: AppFolder, tool_count: usize, width: f32) -> Harness<'static, App> {
    open_with(folder, tool_count, width, Arc::default())
}

/// Avec un faux `updater.exe`, dont les réponses sont choisies par le test.
pub fn open_with(
    folder: AppFolder,
    tool_count: usize,
    width: f32,
    update_program: Arc<FakeUpdater>,
) -> Harness<'static, App> {
    open_with_tools(folder, |_| fake_tools(tool_count), width, update_program)
}

/// Avec les outils choisis par le test.
pub fn open_with_tools(
    folder: AppFolder,
    tools: impl FnOnce(&Arc<Logger>) -> Vec<Box<dyn Tool>>,
    width: f32,
    update_program: Arc<FakeUpdater>,
) -> Harness<'static, App> {
    let (store, problem) = SettingsStore::load(&folder);
    let logger = Arc::new(Logger::new(&folder, &store.values));
    let tools = tools(&logger);
    let themes = Themes::load(&folder);
    let setup = Setup {
        folder,
        store,
        problem,
        logger,
        system_language: Language::French,
        started: Arc::default(),
        update_program,
        update_failed: false,
        restored: Ending::Nothing,
        restarts: Arc::default(),
    };
    // L'outil de test crée son propre contexte : il reprend le thème choisi par l'appli.
    let ctx = egui::Context::default();
    let app = App::new(&ctx, tools, setup);
    let values = app.store.values.clone();
    let mut harness = Harness::builder()
        .with_size(vec2(width, 600.0))
        // Images assez rapprochées pour un double-clic.
        .with_step_dt(0.05)
        // La réponse d'un thread redessine la fenêtre à n'importe quel moment : 4 images ne suffisent pas.
        .with_max_steps(20)
        .with_theme(ctx.theme())
        .with_context_setup(move |ctx| install_look(ctx, &values, &themes))
        .build_ui_state(
            |ui, app: &mut App| {
                app.follow_window(ui.ctx());
                app.show(ui);
            },
            app,
        );
    harness.run();
    harness
}

/// Défile d'abord : le bas des réglages est hors de la fenêtre.
pub fn click(harness: &mut Harness<'_, App>, label: &str) {
    harness.get_by_label(label).scroll_to_me();
    harness.run();
    harness.get_by_label(label).click();
    harness.run();
}

/// RG-695 : l'interrupteur de ce réglage. Son nom est aussi celui de la ligne.
pub fn click_switch(harness: &mut Harness<'_, App>, label: &str) {
    harness
        .get_by_role_and_label(Role::Switch, label)
        .scroll_to_me();
    harness.run();
    harness.get_by_role_and_label(Role::Switch, label).click();
    harness.run();
}

pub fn is_on(harness: &Harness<'_, App>, label: &str) -> bool {
    let switch = harness.get_by_role_and_label(Role::Switch, label);
    switch.accesskit_node().toggled() == Some(Toggled::True)
}

/// RG-696 : tape un nombre, et le valide.
pub fn type_number(harness: &mut Harness<'_, App>, label: &str, number: &str) {
    harness
        .get_by_role_and_label(Role::SpinButton, label)
        .focus();
    harness.run();
    harness.event(egui::Event::Text(number.to_owned()));
    harness.run();
    harness.key_press(Key::Enter);
    harness.run();
}

pub fn shown_number(harness: &Harness<'_, App>, label: &str) -> String {
    let field = harness.get_by_role_and_label(Role::SpinButton, label);
    field.accesskit_node().value().unwrap_or_default()
}

/// L'accueil a aussi une carte du même nom : l'onglet, affiché avant, vient en premier.
pub fn click_tab(harness: &mut Harness<'_, App>, label: &str) {
    harness
        .get_all_by_label(label)
        .next()
        .expect("tab in the bar")
        .click();
    harness.run();
}

/// RG-490 : ouvre une rubrique des Réglages. L'onglet d'un outil a le même nom, mais il vient avant.
pub fn open_section(harness: &mut Harness<'_, App>, label: &str) {
    harness.state_mut().view = View::Settings;
    harness.run_steps(2);
    let rows = harness.get_all_by_role_and_label(Role::Button, label);
    rows.last().expect("row in the menu").click();
    harness.run_steps(3);
}

/// RG-705 : ouvre un onglet de la rubrique affichée.
pub fn open_tab(harness: &mut Harness<'_, App>, label: &str) {
    harness.get_by_role_and_label(Role::Tab, label).click();
    harness.run_steps(3);
}

/// Les onglets de la rubrique affichée, et si chacun est choisi.
pub fn tabs(harness: &Harness<'_, App>) -> Vec<(String, bool)> {
    let tabs = harness.query_all_by_role(Role::Tab).map(|tab| {
        let tab = tab.accesskit_node();
        let is_shown = tab.toggled() == Some(Toggled::True);
        (tab.label().unwrap_or_default(), is_shown)
    });
    tabs.collect()
}

pub fn is_selected(harness: &Harness<'_, App>, label: &str) -> bool {
    let node = harness
        .get_all_by_label(label)
        .next()
        .expect("item in the bar");
    node.accesskit_node().toggled() == Some(Toggled::True)
}

// RG-01 : à l'ouverture, l'accueil, sans outil choisi.
#[test]
fn new_app_opens_on_home() {
    let harness = harness(1);
    assert_eq!(harness.state().view, View::Home);
    harness.get_by_label("Choisir un outil");
    assert!(!is_selected(&harness, "Exemple"));
}

// ADR 0010 : la liste est vide jusqu'au premier outil.
#[test]
fn home_without_tools_says_so() {
    harness(0).get_by_label("Aucun outil disponible.");
}

// F-11, RG-02 : une carte de l'accueil ouvre l'outil, repéré ensuite dans la barre.
#[test]
fn a_home_card_opens_its_tool() {
    let mut harness = harness(2);
    harness
        .get_all_by_label("Autre")
        .last()
        .expect("card on the home page")
        .click();
    harness.run();
    assert_eq!(harness.state().view, View::Tool(1));
    assert!(is_selected(&harness, "Autre"));
    assert!(!is_selected(&harness, "Exemple"));
}

fn tab_width(harness: &Harness<'_, App>, label: &str) -> f32 {
    let tab = harness.get_all_by_label(label).next();
    tab.expect("tab in the bar").rect().width()
}

// RG-62, RG-63 : à 900 px, six onglets se réduisent, sauf celui de l'outil affiché. Le nom des
// autres apparaît au survol.
#[test]
fn tabs_shrink_to_icons_when_space_is_short() {
    let mut harness = harness(6);
    let reduced = tab_width(&harness, "Exemple");
    click_tab(&mut harness, "Exemple");
    assert!(is_selected(&harness, "Exemple"));
    assert!(tab_width(&harness, "Exemple") > reduced);
    assert_eq!(tab_width(&harness, "Autre"), reduced);

    harness.get_by_label("Autre").hover();
    harness.run_steps(120);
    assert_eq!(harness.get_all_by_label("Autre").count(), 2);
}

// RG-63 : avec assez de place, tous les noms sont affichés, outil choisi ou non.
#[test]
fn tabs_show_their_name_when_there_is_room() {
    let mut harness = harness_with_width(6, 1400.0);
    let before = tab_width(&harness, "Exemple");
    assert!(before > tab_width(&harness, "Accueil"));
    click_tab(&mut harness, "Autre");
    assert_eq!(tab_width(&harness, "Exemple"), before);
}

/// Joue les événements de la souris, une image chacun, et rend les ordres envoyés à la fenêtre.
fn window_commands(
    harness: &mut Harness<'_, App>,
    events: impl IntoIterator<Item = egui::Event>,
) -> Vec<ViewportCommand> {
    let mut commands = Vec::new();
    for event in events {
        harness.event(event);
        harness.step();
        commands.extend_from_slice(&harness.output().viewport_output[&ViewportId::ROOT].commands);
    }
    commands
}

fn move_to(at: egui::Pos2) -> egui::Event {
    egui::Event::PointerMoved(at)
}

fn button(at: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}

// RG-64 : réduire, agrandir et fermer.
#[test]
fn window_buttons_send_their_command() {
    for (label, expected) in [
        ("Réduire", ViewportCommand::Minimized(true)),
        ("Agrandir", ViewportCommand::Maximized(true)),
        ("Fermer", ViewportCommand::Close),
    ] {
        let mut harness = harness(0);
        let at = harness.get_by_label(label).rect().center();
        let click = [move_to(at), button(at, true), button(at, false)];
        assert_eq!(window_commands(&mut harness, click), [expected], "{label}");
    }
}

// RG-64 : glisser la zone vide déplace la fenêtre, un double-clic l'agrandit.
#[test]
fn empty_bar_moves_and_maximizes_the_window() {
    let at = pos2(500.0, 20.0);
    let drag = [
        move_to(at),
        button(at, true),
        move_to(at + vec2(40.0, 0.0)),
        move_to(at + vec2(60.0, 0.0)),
    ];
    let commands = window_commands(&mut harness(0), drag);
    assert_eq!(commands, [ViewportCommand::StartDrag]);

    let double_click = [
        move_to(at),
        button(at, true),
        button(at, false),
        button(at, true),
        button(at, false),
    ];
    let commands = window_commands(&mut harness(0), double_click);
    assert_eq!(commands, [ViewportCommand::Maximized(true)]);
}

// RG-64 : glisser un onglet ou un bouton ne déplace pas la fenêtre.
#[test]
fn dragging_a_button_does_not_move_the_window() {
    let mut harness = harness(1);
    let at = harness.get_by_label("Accueil").rect().center();
    let drag = [
        move_to(at),
        button(at, true),
        move_to(at + vec2(15.0, 0.0)),
        move_to(at + vec2(18.0, 0.0)),
    ];
    assert_eq!(window_commands(&mut harness, drag), []);
}

// RG-64 : un coin redimensionne, même par-dessus un bouton. Pas quand la fenêtre est agrandie.
#[test]
fn edges_resize_the_window_unless_maximized() {
    for maximized in [false, true] {
        let mut harness = harness(0);
        let viewport = harness.input_mut().viewports.entry(ViewportId::ROOT);
        viewport.or_default().maximized = Some(maximized);
        harness.run();
        // L'outil de test ajoute une marge : le coin est celui du bouton Fermer.
        let corner = harness.get_by_label("Fermer").rect().right_top() + vec2(-2.0, 2.0);
        let commands = window_commands(&mut harness, [move_to(corner), button(corner, true)]);
        let resize = ViewportCommand::BeginResize(ResizeDirection::NorthEast);
        assert_eq!(commands.contains(&resize), !maximized);
    }
}

// RG-03, RG-27 : le bouton Accueil ramène à l'accueil, et changer de page ne perd pas le texte saisi.
#[test]
fn home_button_goes_home_without_losing_text() {
    let mut harness = harness(2);
    click_tab(&mut harness, "Exemple");
    harness.get_by_role(Role::TextInput).focus();
    harness.run();
    harness.get_by_role(Role::TextInput).type_text("faux texte");
    harness.run();

    click(&mut harness, "Accueil");
    assert_eq!(harness.state().view, View::Home);
    click_tab(&mut harness, "Autre");
    assert_eq!(
        harness.get_by_role(Role::TextInput).value().as_deref(),
        Some("")
    );
    click_tab(&mut harness, "Exemple");
    assert_eq!(
        harness.get_by_role(Role::TextInput).value().as_deref(),
        Some("faux texte")
    );
}

/// Compte les fois où l'appli lui dit qu'il n'est plus affiché.
struct WatchedTool(Rc<Cell<usize>>);

impl Tool for WatchedTool {
    fn icon(&self) -> &'static str {
        egui_phosphor::regular::KEY
    }
    fn name(&self, _language: Language) -> &str {
        "Suivi"
    }
    fn description(&self, _language: Language) -> &str {
        "Description"
    }
    fn ui(&mut self, _ui: &mut egui::Ui, _language: Language) {}
    fn hidden(&mut self, _ctx: &egui::Context) {
        self.0.set(self.0.get() + 1);
    }
}

// RG-147 : l'outil est prévenu quand on le quitte, une fois, et seulement lui.
#[test]
fn a_tool_is_told_when_it_is_left() {
    let left = Rc::new(Cell::new(0));
    let counter = Rc::clone(&left);
    let tools = move |_: &Arc<Logger>| {
        let mut tools = fake_tools(1);
        tools.push(Box::new(WatchedTool(counter)));
        tools
    };
    let mut harness = open_with_tools(AppFolder::new(None), tools, 900.0, Arc::default());
    click_tab(&mut harness, "Exemple");
    click_tab(&mut harness, "Suivi");
    click_tab(&mut harness, "Suivi");
    assert_eq!(left.get(), 0);
    for (count, page) in ["Exemple", "Accueil", "Réglages"].into_iter().enumerate() {
        click_tab(&mut harness, page);
        assert_eq!(left.get(), count + 1, "{page}");
        click_tab(&mut harness, "Suivi");
    }
}

// F-10, F-20, RG-36 : la langue change tout de suite, outils compris.
#[test]
fn language_applies_immediately() {
    let mut harness = harness(1);
    click(&mut harness, "Réglages");
    assert!(is_selected(&harness, "Réglages"));
    click(&mut harness, "English");
    assert!(harness.query_by_label("Langue").is_none());
    harness.get_by_label("Language");
    assert!(is_selected(&harness, "English"));
    harness.get_by_label("Sample");
}

// F-08, RG-36 : le thème change tout de suite.
#[test]
fn theme_applies_immediately() {
    let mut harness = harness(0);
    click(&mut harness, "Réglages");
    for (label, theme) in [("Clair", egui::Theme::Light), ("Sombre", egui::Theme::Dark)] {
        click(&mut harness, label);
        assert_eq!(harness.ctx.theme(), theme);
        assert_eq!(
            harness.ctx.global_style().visuals.dark_mode,
            theme == egui::Theme::Dark
        );
    }
}

// Tout est utilisable au clavier : Tab pour se déplacer, Entrée pour activer.
#[test]
fn keyboard_reaches_the_settings() {
    let mut harness = harness(1);
    for _ in 0..20 {
        if harness.get_by_label("Réglages").is_focused() {
            break;
        }
        harness.key_press(Key::Tab);
        harness.run();
    }
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(harness.state().view, View::Settings);
}

// RG-04, RG-63 : à la taille minimale, rien ne sort de la fenêtre et rien ne se superpose, dans
// les deux langues, avec ou sans messages. Il reste de quoi attraper la fenêtre.
#[test]
fn nothing_is_cut_or_overlaps_at_minimum_size() {
    for language in Language::ALL {
        for view in [View::Home, View::Settings, View::Tool(0)] {
            for notices in [&[][..], &ALL_NOTICES] {
                check_layout(language, view, notices, State::Idle);
            }
        }
        for section in Section::APP {
            check_section(language, section, State::Idle);
        }
    }
}

fn check_layout(language: Language, view: View, notices: &[Notice], updates: State) {
    check_page(language, (view, Section::default()), notices, updates);
}

fn check_section(language: Language, section: Section, updates: State) {
    check_page(language, (View::Settings, section), &[], updates);
}

fn check_page(
    language: Language,
    (view, section): (View, Section),
    notices: &[Notice],
    updates: State,
) {
    let mut window = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(900.0, 600.0));
    let mut harness = harness(6);
    let app = harness.state_mut();
    app.store.values.language = Some(language);
    app.view = view;
    app.section = section;
    app.notices = notices.to_vec();
    app.updates.show_in_tests(updates);
    harness.run();
    let place = format!(
        "{language:?} {view:?} {section:?} {updates:?}, {} messages",
        notices.len()
    );

    // Le bas des Réglages, et de l'accueil sous une pile de messages, s'atteint en défilant.
    if view == View::Settings || !notices.is_empty() {
        window.max.y = f32::INFINITY;
    }
    // Les textes longs passent à la ligne au lieu de sortir de la fenêtre.
    for node in harness.query_all_by_role(Role::Label) {
        let rect = node.rect();
        assert!(window.contains_rect(rect), "{place} {rect:?}");
    }
    let mut buttons: Vec<egui::Rect> = Vec::new();
    for node in harness.query_all_by_role(Role::Button) {
        let rect = node.rect();
        assert!(window.contains_rect(rect), "{place} {rect:?}");
        for other in &buttons {
            let overlap = rect.intersect(*other);
            assert!(
                overlap.width() <= 0.5 || overlap.height() <= 0.5,
                "{place} {rect:?} {other:?}"
            );
        }
        buttons.push(rect);
    }
    // Accueil, six onglets, Réglages, les trois boutons de la fenêtre et une croix par message.
    assert!(buttons.len() >= 11 + notices.len(), "{place}");
    let bar = buttons.iter().filter(|rect| rect.top() < 1.0);
    let used: f32 = bar.map(|rect| rect.width()).sum();
    assert!(window.width() - used >= 100.0, "{place}");
}

/// Le numéro le plus long qui reste vraisemblable.
fn long_version() -> Version {
    "100.100.100".parse().expect("valid version")
}

// RG-04, RG-54 : de même pour chaque état d'une mise à jour.
#[test]
fn every_update_state_fits_at_minimum_size() {
    let failures = [
        Failure::Network,
        Failure::Refused,
        Failure::Invalid,
        Failure::Disk,
        Failure::Unavailable,
    ];
    let mut states = vec![
        State::Checking,
        State::UpToDate,
        State::Available(long_version()),
        State::Downloading(long_version()),
        State::Ready(long_version(), Digest([7; 32])),
    ];
    states.extend(failures.map(State::Failed));
    for language in Language::ALL {
        for state in &states {
            check_section(language, Section::About, *state);
        }
        for notice in [Notice::UpdateAvailable, Notice::UpdateReady] {
            let notice = [notice(long_version())];
            check_layout(language, View::Home, &notice, State::Idle);
        }
        let failures = failures.map(Notice::UpdateSearchFailed);
        check_layout(language, View::Home, &failures, State::Idle);
    }
}

const ALL_NOTICES: [Notice; 7] = [
    Notice::FolderReadOnly,
    Notice::SettingsSetAside,
    Notice::SettingsStuck,
    Notice::SettingsNotSaved,
    Notice::FolderNotOpened,
    Notice::ContentNotSaved,
    Notice::UpdateNotInstalled,
];

pub fn log(test: &TestFolder) -> String {
    let mut text = String::new();
    for file in fs::read_dir(test.path().join(LOGS)).expect("logs folder") {
        let path = file.expect("readable entry").path();
        text += &fs::read_to_string(path).expect("log file");
    }
    text
}

// RG-36, RG-38, RG-59 : thème, langue et durée du journal sont retrouvés à l'ouverture suivante.
#[test]
fn choices_are_kept_after_a_restart() {
    let test = TestFolder::new();
    let mut harness = open(test.app_folder(), 0, 900.0);
    assert!(harness.state().notices.is_empty());
    click(&mut harness, "Réglages");
    // Sans choix de ma part, rien n'est écrit.
    assert!(!test.names().contains(&SETTINGS_FILE.to_owned()));
    click(&mut harness, "Clair");
    open_section(&mut harness, "Journal");
    type_number(&mut harness, "Durée de conservation (jours)", "30");
    open_section(&mut harness, "Apparence");
    click(&mut harness, "English");
    drop(harness);

    let mut harness = open(test.app_folder(), 0, 900.0);
    assert_eq!(harness.ctx.theme(), egui::Theme::Light);
    click(&mut harness, "Settings");
    assert!(is_selected(&harness, "Light") && is_selected(&harness, "English"));
    open_section(&mut harness, "Log");
    assert_eq!(shown_number(&harness, "Keep for (days)"), "30");
}

// RG-65, RG-66 : le niveau et l'arrêt du journal s'appliquent tout de suite, et sont retrouvés.
#[test]
fn the_log_can_be_configured_and_disabled() {
    let test = TestFolder::new();
    let mut harness = open(test.app_folder(), 0, 900.0);
    open_section(&mut harness, "Journal");
    assert!(is_on(&harness, "Tenir un journal") && is_selected(&harness, "Informations"));
    assert!(!test.names().contains(&LOGS.to_owned()));
    click(&mut harness, "Débogage");
    let before = log(&test);
    assert!(before.ends_with("DEBUG settings saved\n"), "{before}");

    click_switch(&mut harness, "Tenir un journal");
    let level = harness.get_by_label("Débogage");
    assert!(level.accesskit_node().is_disabled());
    open_section(&mut harness, "Apparence");
    click(&mut harness, "Clair");
    harness.state().logger.write(Event::SettingsStuck);
    assert_eq!(log(&test), before);
    drop(harness);

    let mut harness = open(test.app_folder(), 0, 900.0);
    harness.state().logger.write(Event::SettingsStuck);
    assert_eq!(log(&test), before);
    open_section(&mut harness, "Journal");
    assert!(!is_on(&harness, "Tenir un journal") && is_selected(&harness, "Débogage"));
}

// RG-42 : réduire la durée supprime tout de suite les fichiers devenus trop vieux.
#[test]
fn a_shorter_duration_cleans_the_log_immediately() {
    let test = TestFolder::new();
    let mut harness = open(test.app_folder(), 0, 900.0);
    let ten_days_ago = chrono::Local::now().date_naive() - chrono::Days::new(10);
    let old = test.path().join(LOGS).join(format!("{ten_days_ago}.log"));
    fs::create_dir_all(test.path().join(LOGS)).expect("logs folder created");
    fs::write(&old, "fake").expect("fake log written");
    open_section(&mut harness, "Journal");
    type_number(&mut harness, "Durée de conservation (jours)", "7");
    // Le nettoyage se fait dans un autre fil.
    for _ in 0..200 {
        if !old.exists() {
            return;
        }
        thread::sleep(std::time::Duration::from_millis(10));
    }
    panic!("the old log is still there");
}

// RG-41 : dossier non modifiable, l'appli démarre, avertit, fonctionne et n'enregistre rien.
#[test]
fn a_read_only_folder_is_announced_and_stays_empty() {
    let test = TestFolder::new();
    test.set_read_only(true);
    let mut harness = open(test.app_folder(), 0, 900.0);
    harness.get_by_label_contains("n'est pas modifiable");
    click(&mut harness, "Réglages");
    click(&mut harness, "Clair");
    assert_eq!(harness.ctx.theme(), egui::Theme::Light);
    open_section(&mut harness, "Journal");
    let open_logs = harness.get_by_label("Ouvrir le dossier");
    assert!(open_logs.accesskit_node().is_disabled());
    assert!(test.names().is_empty());

    click(&mut harness, "Masquer ce message");
    assert!(harness.query_by_label_contains("modifiable").is_none());
}

// RG-37 : un fichier illisible est signalé à l'écran et dans le journal, sans citer son contenu.
#[test]
fn unreadable_settings_are_announced() {
    let test = TestFolder::new();
    fs::write(test.path().join(SETTINGS_FILE), "faux-repere = ").expect("fake settings");
    let harness = open(test.app_folder(), 0, 900.0);
    harness.get_by_label_contains("était illisible");
    let log = log(&test);
    assert!(
        log.contains("WARN  settings unreadable, set aside"),
        "{log}"
    );
    assert!(!log.contains("faux-repere"), "{log}");
}

// Disque plein ou fichier bloqué : un message, et l'appli continue. Un essai réussi l'efface.
#[test]
fn a_failed_save_is_announced_until_it_works() {
    let test = TestFolder::new();
    let blocker = test.path().join(CACHE);
    fs::write(&blocker, "").expect("fake file written");
    let mut harness = open(test.app_folder(), 0, 900.0);
    click(&mut harness, "Réglages");
    click(&mut harness, "Clair");
    harness.get_by_label_contains("n'ont pas pu être enregistrés");
    assert!(log(&test).contains("ERROR settings not saved: "));

    fs::remove_file(&blocker).expect("fake file removed");
    click(&mut harness, "Sombre");
    assert!(harness.state().notices.is_empty());
    assert!(test.names().contains(&SETTINGS_FILE.to_owned()));
}
