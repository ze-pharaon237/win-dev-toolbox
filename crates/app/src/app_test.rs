use eframe::egui::{
    Key, ResizeDirection, ViewportCommand, ViewportId, accesskit::Role, accesskit::Toggled, pos2,
    vec2,
};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};

use super::*;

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

fn fake_tools(count: usize) -> Vec<Box<dyn Tool>> {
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

/// L'appli à la taille minimale (RG-04), en français.
fn harness(tool_count: usize) -> Harness<'static, App> {
    harness_with_width(tool_count, 900.0)
}

fn harness_with_width(tool_count: usize, width: f32) -> Harness<'static, App> {
    let ctx_ready = Arc::new(AtomicBool::new(false));
    let app = App {
        tools: fake_tools(tool_count),
        view: View::Home,
        language: Language::French,
        started: ctx_ready,
    };
    let mut harness = Harness::builder()
        .with_size(vec2(width, 600.0))
        // Images assez rapprochées pour un double-clic.
        .with_step_dt(0.05)
        .with_context_setup(|ctx| {
            style::install(ctx);
            theme::install(ctx);
        })
        .build_ui_state(|ui, app: &mut App| app.show(ui), app);
    harness.run();
    harness
}

fn click(harness: &mut Harness<'_, App>, label: &str) {
    harness.get_by_label(label).click();
    harness.run();
}

/// L'accueil a aussi une carte du même nom : l'onglet, affiché avant, vient en premier.
fn click_tab(harness: &mut Harness<'_, App>, label: &str) {
    harness
        .get_all_by_label(label)
        .next()
        .expect("tab in the bar")
        .click();
    harness.run();
}

fn is_selected(harness: &Harness<'_, App>, label: &str) -> bool {
    let node = harness
        .get_all_by_label(label)
        .next()
        .expect("item in the bar");
    node.accesskit_node().toggled() == Some(Toggled::True)
}

// RG-01 : à l'ouverture, l'accueil, sans outil choisi.
#[test]
fn new_app_opens_on_home() {
    let app = App::new(
        &egui::Context::default(),
        fake_tools(1),
        Language::French,
        Arc::default(),
    );
    assert_eq!(app.view, View::Home);
    let harness = harness(1);
    harness.get_by_label("Choisis un outil");
    assert!(!is_selected(&harness, "Exemple"));
}

// ADR 0004 : la liste est vide jusqu'à la livraison 4.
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
// les deux langues. Il reste de quoi attraper la fenêtre.
#[test]
fn nothing_is_cut_or_overlaps_at_minimum_size() {
    let window = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(900.0, 600.0));
    for language in Language::ALL {
        for view in [View::Home, View::Settings, View::Tool(0)] {
            let mut harness = harness(6);
            let app = harness.state_mut();
            app.language = language;
            app.view = view;
            harness.run();

            let mut buttons: Vec<egui::Rect> = Vec::new();
            for node in harness.query_all_by_role(Role::Button) {
                let rect = node.rect();
                assert!(window.contains_rect(rect), "{language:?} {view:?} {rect:?}");
                for other in &buttons {
                    let overlap = rect.intersect(*other);
                    assert!(
                        overlap.width() <= 0.5 || overlap.height() <= 0.5,
                        "{language:?} {view:?} {rect:?} {other:?}"
                    );
                }
                buttons.push(rect);
            }
            // Accueil, six onglets, Réglages et les trois boutons de la fenêtre.
            assert!(buttons.len() >= 11);
            let bar = buttons.iter().filter(|rect| rect.top() < 1.0);
            let used: f32 = bar.map(|rect| rect.width()).sum();
            assert!(window.width() - used >= 100.0, "{language:?} {view:?}");
        }
    }
}
