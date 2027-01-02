//! Le menu à gauche des Réglages, leurs onglets et leurs blocs (ADR 0052, RG-490 à RG-494, RG-496, RG-705 à
//! RG-709, RG-742 à RG-744). RG-495 et RG-710 : `app_notifications_test.rs`. RG-707 : `app_themes_test.rs`.

use eframe::egui::{Key, accesskit::Role, accesskit::Toggled};
use egui_kittest::{Harness, kittest::NodeT, kittest::Queryable};

use super::{
    app_test::{
        click, click_tab, fake_tools, is_on, open_section, open_tab, open_with_tools, shown_number,
        tabs,
    },
    *,
};
use crate::{
    test_bench::{TestFolder, each_shape},
    tools,
};

/// Un outil avec deux onglets de réglages, assez longs pour défiler.
struct ConfigurableTool(&'static str);

impl Tool for ConfigurableTool {
    fn icon(&self) -> &'static str {
        egui_phosphor::regular::KEY
    }
    fn name(&self, _language: Language) -> &str {
        self.0
    }
    fn description(&self, _language: Language) -> &str {
        ""
    }
    fn ui(&mut self, _ui: &mut egui::Ui, _language: Language) {}
    fn settings_name(&self) -> Option<&'static str> {
        Some(self.0)
    }
    fn settings_tabs(&self, _language: Language) -> Vec<&'static str> {
        vec!["Un", "Deux"]
    }
    fn show_settings(&mut self, ui: &mut egui::Ui, tab: usize, _language: Language) {
        let name = ["", "deux "][tab];
        for number in 0..60 {
            ui.label(format!("{} {name}{number}", self.0));
        }
    }
}

/// « Exemple » n'a pas de réglage. « Alpha » et « Beta » en ont.
fn harness() -> Harness<'static, App> {
    let mut tools = fake_tools(1);
    tools.push(Box::new(ConfigurableTool("Alpha")));
    tools.push(Box::new(ConfigurableTool("Beta")));
    let mut harness = open_with_tools(AppFolder::new(None), |_| tools, 900.0, Arc::default());
    harness.state_mut().notices.clear();
    harness.run();
    harness
}

/// Les lignes du menu, de haut en bas : leur nom, et si leur rubrique est affichée.
fn menu(harness: &Harness<'_, App>) -> Vec<(String, bool)> {
    let bar = harness.get_by_label("Accueil").rect().bottom();
    let rows = harness.get_all_by_role(Role::Button).filter(|node| {
        let rect = node.rect();
        rect.top() > bar && rect.right() < 200.0
    });
    rows.map(|node| {
        let node = node.accesskit_node();
        let is_current = node.toggled() == Some(Toggled::True);
        (node.label().unwrap_or_default(), is_current)
    })
    .collect()
}

fn current(harness: &Harness<'_, App>) -> Vec<String> {
    let rows = menu(harness).into_iter();
    rows.filter(|row| row.1).map(|row| row.0).collect()
}

fn top(harness: &Harness<'_, App>, label: &str) -> f32 {
    harness.get_by_label(label).rect().top()
}

// RG-491 : les réglages de l'appli, puis « Outils ». Un outil sans réglage n'y est pas.
#[test]
fn the_menu_lists_the_app_then_the_tools() {
    let mut harness = harness();
    click(&mut harness, "Réglages");
    let names: Vec<String> = menu(&harness).into_iter().map(|row| row.0).collect();
    let expected = [
        "Apparence",
        "Journal",
        "Données",
        "À propos",
        "Alpha",
        "Beta",
    ];
    assert_eq!(names, expected);
    let title = top(&harness, "Outils");
    let rows = harness.get_all_by_role_and_label(Role::Button, "Alpha");
    let first_tool = rows.last().expect("row in the menu").rect().top();
    assert!(top(&harness, "À propos") < title && title < first_tool);
}

// RG-491 : sans outil à régler, pas de titre « Outils ».
#[test]
fn the_tools_title_needs_a_tool_with_settings() {
    let tools = |_: &Arc<Logger>| fake_tools(2);
    let mut harness = open_with_tools(AppFolder::new(None), tools, 900.0, Arc::default());
    click(&mut harness, "Réglages");
    assert_eq!(menu(&harness).len(), Section::APP.len());
    assert!(harness.query_by_label("Outils").is_none());
}

// RG-490, RG-493 : une seule rubrique affichée, et marquée dans le menu.
#[test]
fn only_the_chosen_section_is_shown() {
    let mut harness = harness();
    let shown = [
        ("Apparence", "Thème"),
        ("Journal", "Durée de conservation"),
        ("Données", "Sauvegarder les données"),
        ("À propos", "Version"),
        ("Alpha", "Alpha 0"),
        ("Beta", "Beta 0"),
    ];
    for (section, _) in shown {
        open_section(&mut harness, section);
        assert_eq!(current(&harness), [section]);
        for (other, content) in shown {
            let is_shown = harness.query_by_label(content).is_some();
            assert_eq!(is_shown, other == section, "{section} {content}");
        }
    }
}

// RG-494 : Apparence d'abord, puis la dernière rubrique affichée.
#[test]
fn the_last_section_is_shown_again() {
    let mut harness = harness();
    click(&mut harness, "Réglages");
    assert_eq!(current(&harness), ["Apparence"]);
    open_section(&mut harness, "Journal");
    click_tab(&mut harness, "Exemple");
    assert!(harness.query_by_label("Durée de conservation").is_none());
    click(&mut harness, "Réglages");
    assert_eq!(current(&harness), ["Journal"]);
}

// RG-492 : le menu ne bouge pas, et chaque rubrique garde sa position de défilement.
#[test]
fn each_section_keeps_its_scroll_position() {
    let mut harness = harness();
    open_section(&mut harness, "Alpha");
    let (menu_top, start) = (top(&harness, "Journal"), top(&harness, "Alpha 0"));
    harness.get_by_label("Alpha 59").scroll_to_me();
    harness.run();
    let scrolled = top(&harness, "Alpha 0");
    assert!(scrolled < start - 100.0);
    assert_eq!(top(&harness, "Journal"), menu_top);

    open_section(&mut harness, "Beta");
    assert_eq!(top(&harness, "Beta 0"), start);
    open_section(&mut harness, "Alpha");
    assert_eq!(top(&harness, "Alpha 0"), scrolled);
}

// RG-705, RG-708, RG-709 : un seul onglet affiché, retrouvé à sa place. Le titre et les onglets ne défilent pas.
#[test]
fn each_tab_keeps_its_place() {
    let mut harness = harness();
    open_section(&mut harness, "Alpha");
    let shown = |harness: &Harness<'_, App>| -> Vec<bool> {
        tabs(harness).into_iter().map(|tab| tab.1).collect()
    };
    let bar = |harness: &Harness<'_, App>| harness.get_by_role_and_label(Role::Tab, "Un").rect();
    assert_eq!(shown(&harness), [true, false]);
    let (fixed, start) = (bar(&harness), top(&harness, "Alpha 0"));
    harness.get_by_label("Alpha 59").scroll_to_me();
    harness.run();
    let scrolled = top(&harness, "Alpha 0");
    assert!(scrolled < start - 100.0);
    assert_eq!(bar(&harness), fixed);

    open_tab(&mut harness, "Deux");
    assert_eq!(shown(&harness), [false, true]);
    assert!(harness.query_by_label("Alpha 0").is_none());
    assert_eq!(top(&harness, "Alpha deux 0"), start);

    // Chaque rubrique a son dernier onglet, même après être passé sur un outil.
    open_section(&mut harness, "Beta");
    assert_eq!(shown(&harness), [true, false]);
    click_tab(&mut harness, "Exemple");
    open_section(&mut harness, "Alpha");
    assert_eq!(shown(&harness), [false, true]);
    open_tab(&mut harness, "Un");
    assert_eq!(top(&harness, "Alpha 0"), scrolled);
}

// RG-742 : l'appli, ses dossiers et ses mises à jour dans la même rubrique.
#[test]
fn the_about_section_shows_the_folders_and_the_updates() {
    let folder = TestFolder::new();
    let tools = |_: &Arc<Logger>| fake_tools(1);
    let mut harness = open_with_tools(folder.app_folder(), tools, 1400.0, Arc::default());
    open_section(&mut harness, "À propos");
    harness.get_by_label(crate::APP_NAME);
    harness.get_by_label(env!("CARGO_PKG_VERSION"));
    let root = folder.path();
    for path in [
        root.to_owned(),
        root.join("settings.toml"),
        root.join("session"),
    ] {
        harness.get_by_label(&path.display().to_string());
    }
    click(&mut harness, "Ouvrir");
    assert!(harness.state().notices.is_empty());
    harness.get_by_label("Rechercher maintenant");
    assert!(!is_on(&harness, "Recherche automatique"));
}

// RG-743 : l'interrupteur est à gauche de son nom, hors de toute carte.
#[test]
fn a_switch_comes_before_its_name() {
    let mut harness = harness();
    open_section(&mut harness, "Journal");
    let name = "Tenir un journal";
    let switch = harness.get_by_role_and_label(Role::Switch, name).rect();
    let label = harness.get_by_role_and_label(Role::Label, name).rect();
    let title = harness.get_by_role_and_label(Role::Label, "Journal").rect();
    assert!(switch.right() < label.left());
    assert_eq!(switch.left(), title.left());
    assert!((switch.center().y - label.center().y).abs() < 1.5);
}

// RG-745 : le nom au bord gauche de la page, et les deux réponses à droite, au bord des cartes.
#[test]
fn two_answers_are_on_the_right() {
    let mut harness = harness();
    open_section(&mut harness, "Apparence");
    let label = |name: &str| harness.get_by_role_and_label(Role::Label, name).rect();
    let choice = |name: &str| {
        harness
            .get_by_role_and_label(Role::RadioButton, name)
            .rect()
    };
    assert_eq!(label("Langue").left(), label("Apparence").left());
    assert!(choice("Français").left() > label("Langue").right());
    let button = harness.get_by_label("Par défaut : Zoom de l'appli").rect();
    // La marge de la carte et sa bordure, puis celle du cadre des réponses.
    let page = button.right() + 17.0;
    assert!((choice("English").right() + 2.0 - page).abs() < 1.5);
}

/// Les cartes peintes qui entourent ce nom, de la plus grande à la plus petite.
fn cards_around(harness: &Harness<'_, App>, label: &str) -> usize {
    let name = harness.get_by_role_and_label(Role::Label, label).rect();
    let page = harness.ctx.content_rect();
    let radius = egui::CornerRadius::same(style::CARD_RADIUS);
    let mut count = 0;
    each_shape(harness, |shape| {
        if let egui::Shape::Rect(shape) = shape
            && shape.corner_radius == radius
            && shape.rect.contains_rect(name)
            && shape.rect.width() < page.width()
        {
            count += 1;
        }
    });
    count
}

// RG-743, RG-745 : une seule carte, même autour de lignes grisées ensemble. Aucune autour d'un interrupteur ni
// d'un réglage à deux réponses.
#[test]
fn a_setting_has_one_card_or_none() {
    let folder = TestFolder::new();
    let app_folder = folder.app_folder();
    let tools = |logger: &Arc<Logger>| tools::all(logger, &app_folder);
    let mut harness = open_with_tools(folder.app_folder(), tools, 900.0, Arc::default());
    for (section, tab, name, expected) in [
        ("Apparence", "", "Langue", 0),
        ("Apparence", "", "Zoom de l'appli", 1),
        ("Journal", "", "Tenir un journal", 0),
        ("Journal", "", "Niveau", 1),
        ("Journal", "", "Durée de conservation", 1),
        ("À propos", "", "Recherche automatique", 0),
        ("À propos", "", "Fréquence", 1),
        ("Données", "", "Sauvegarder les données", 1),
        ("Données", "", "Réinitialiser les réglages", 1),
        ("Trivy", "Scan", "Version proposée", 0),
        ("Trivy", "Scan", "Dépôts Maven pour les pom.xml", 1),
        ("Trivy", "Bases et espace", "Mise à jour des bases", 0),
        ("Trivy", "Bases et espace", "Version de Trivy", 1),
        (
            "Bloc-notes",
            "Styles",
            "Lignes affichées d'un bloc de code",
            1,
        ),
    ] {
        open_section(&mut harness, section);
        if !tab.is_empty() {
            open_tab(&mut harness, tab);
        }
        let name_node = harness.get_by_role_and_label(Role::Label, name);
        name_node.scroll_to_me();
        harness.run();
        assert_eq!(cards_around(&harness, name), expected, "{section} {name}");
    }
}

// RG-744 : 972 points au plus, et toute la place à la taille minimale.
#[test]
fn the_page_uses_more_of_a_wide_window() {
    for (width, expected) in [(1600.0, 972.0), (900.0, 646.0)] {
        let folder = TestFolder::new();
        let tools = |_: &Arc<Logger>| fake_tools(1);
        let mut harness = open_with_tools(folder.app_folder(), tools, width, Arc::default());
        open_section(&mut harness, "Journal");
        let title = harness.get_by_role_and_label(Role::Label, "Journal").rect();
        let button = harness.get_by_label("Ouvrir le dossier").rect();
        // La marge de la carte et sa bordure. À 900, la barre de défilement prend 16 points.
        let page = button.right() + 17.0 - title.left();
        assert!((page - expected).abs() < 3.0, "{width}: {page}");
    }
}

// RG-493 : le menu s'utilise au clavier, avec `Entrée` ou `Espace`.
#[test]
fn the_menu_works_with_the_keyboard() {
    for key in [Key::Enter, Key::Space] {
        let mut harness = harness();
        click(&mut harness, "Réglages");
        for _ in 0..30 {
            if harness.get_by_label("Journal").is_focused() {
                break;
            }
            harness.key_press(Key::Tab);
            harness.run();
        }
        harness.key_press(key);
        harness.run();
        assert_eq!(current(&harness), ["Journal"], "{key:?}");
    }
}

// RG-496 : chaque réglage est dans le bloc de son sujet, et les blocs sont espacés.
#[test]
fn long_settings_are_grouped_in_blocks() {
    let folder = TestFolder::new();
    let app_folder = folder.app_folder();
    let tools = |logger: &Arc<Logger>| tools::all(logger, &app_folder);
    let mut harness = open_with_tools(folder.app_folder(), tools, 900.0, Arc::default());
    // La rubrique, l'onglet, puis chaque bloc et ses réglages.
    type Blocks<'a> = &'a [(&'a str, &'a [&'a str])];
    let keeping = "Conservation";
    let pages: [(&str, &str, Blocks<'_>); 7] = [
        (
            "JWT",
            "",
            &[
                (
                    keeping,
                    &[
                        "Historique des tokens",
                        "À la fermeture",
                        "Conserver aussi les secrets et les clés",
                    ],
                ),
                (
                    "Saisie",
                    &["Délai avant mise à jour", "Taille maximale d'un texte"],
                ),
            ],
        ),
        (
            "Ansible Vault",
            "",
            &[
                (keeping, &["À la fermeture"]),
                (
                    "Saisie",
                    &["Délai avant mise à jour", "Taille maximale d'un texte"],
                ),
            ],
        ),
        (
            "Trivy",
            "Scan",
            &[
                (
                    "Analyse",
                    &[
                        "Dépôts Maven pour les pom.xml",
                        "Inclure les dépendances de développement",
                        "Inclure les dépendances de test",
                    ],
                ),
                ("Résultats", &["Version proposée", "Notifications"]),
            ],
        ),
        (
            "Trivy",
            "Bases et espace",
            &[
                (
                    "Trivy et ses bases",
                    &["Mise à jour des bases", "Version de Trivy"],
                ),
                ("Espace disque", &["Espace libre à préserver"]),
            ],
        ),
        (
            "Bloc-notes",
            "Écriture",
            &[
                ("Saisie", &["Mettre en forme pendant la saisie"]),
                (
                    "Clavier",
                    &[
                        "Touche des raccourcis",
                        "Déplacer avec les flèches haut et bas",
                    ],
                ),
            ],
        ),
        (
            "Bloc-notes",
            "Styles",
            &[
                (
                    "Accordéons et citations",
                    &["Accordéon", "Accordéon du jour", "Citation"],
                ),
                ("Titres", &["H1", "H6"]),
                ("Blocs de code", &["Lignes affichées d'un bloc de code"]),
            ],
        ),
        (
            "Bloc-notes",
            "Fichiers",
            &[
                (
                    "Enregistrement",
                    &[
                        "Enregistrer les notes automatiquement",
                        "Enregistrer les fichiers automatiquement",
                    ],
                ),
                ("Notes chiffrées", &["Redemander l'authentification après"]),
                (
                    "Corbeille et dossier",
                    &["Conserver les notes supprimées", "Dossier des notes"],
                ),
                (
                    "Taille et mémoire",
                    &[
                        "Taille maximale d'une note",
                        "Taille des notes ouvertes",
                        "Conserver en mémoire les notes non enregistrées",
                    ],
                ),
            ],
        ),
    ];
    for (section, tab, blocks) in pages {
        open_section(&mut harness, section);
        if !tab.is_empty() {
            open_tab(&mut harness, tab);
        }
        let rect = |label: &str| harness.get_by_role_and_label(Role::Label, label).rect();
        let mut bottom = f32::NEG_INFINITY;
        for (title, rows) in blocks {
            // Plus d'espace qu'entre deux lignes d'un même bloc.
            assert!(
                rect(title).top() > bottom + style::SECTION_SPACING,
                "{title}"
            );
            bottom = rect(title).bottom();
            for row in *rows {
                assert!(rect(row).top() > bottom, "{row}");
                bottom = rect(row).bottom();
            }
        }
    }
}

// RG-693, RG-694 : les boutons et les raccourcis changent la même valeur, retrouvée à l'ouverture suivante.
#[test]
fn the_app_zoom_is_kept() {
    let folder = TestFolder::new();
    let open = || {
        open_with_tools(
            folder.app_folder(),
            |_| fake_tools(1),
            900.0,
            Arc::default(),
        )
    };
    let press = |harness: &mut Harness<'_, App>, key| {
        harness.key_press_modifiers(egui::Modifiers::COMMAND, key);
        harness.run();
    };
    let mut harness = open();
    open_section(&mut harness, "Apparence");
    // La barre de titre, affichée avant, a aussi un bouton « Agrandir » et un bouton « Réduire ».
    let zoom_in = harness.get_all_by_label("Agrandir").last();
    zoom_in.expect("the zoom button").click();
    harness.run();
    assert_eq!(harness.ctx.zoom_factor(), 1.1);
    press(&mut harness, Key::Plus);
    assert_eq!(shown_number(&harness, "Zoom de l'appli (%)"), "120");
    drop(harness);

    let mut harness = open();
    harness.run();
    assert_eq!(harness.ctx.zoom_factor(), 1.2);
    for _ in 0..20 {
        press(&mut harness, Key::Plus);
    }
    assert_eq!(harness.ctx.zoom_factor(), 2.0);
    for _ in 0..20 {
        press(&mut harness, Key::Minus);
    }
    assert_eq!(harness.ctx.zoom_factor(), 0.5);
    open_section(&mut harness, "Apparence");
    let zoom_out = harness.get_all_by_label("Réduire").last();
    let zoom_out = zoom_out.expect("the zoom button");
    assert!(zoom_out.accesskit_node().is_disabled());
    click(&mut harness, "Par défaut : Zoom de l'appli");
    assert_eq!(harness.ctx.zoom_factor(), 1.0);
    assert_eq!(harness.state().store.values.zoom, 100);
}

// RG-694 : une valeur impossible ne grossit pas l'appli, et laisse les autres réglages.
#[test]
fn a_damaged_app_zoom_is_ignored() {
    for written in ["500", "0", "\"grand\"", "1.5"] {
        let text = format!("log_days = 30\nzoom = {written}\n");
        let settings: Settings = toml::from_str(&text).expect("readable settings");
        assert_eq!(
            (settings.zoom, settings.log_days.get()),
            (100, 30),
            "{written}"
        );
    }
}

// RG-685 : dans une note, les touches changent la note. Ailleurs, toute l'appli.
#[test]
fn the_keys_go_to_the_note_that_has_the_keyboard() {
    let tools = |logger: &Arc<Logger>| -> Vec<Box<dyn Tool>> {
        vec![Box::new(tools::notepad::NotepadTool::new(
            logger.clone(),
            None,
        ))]
    };
    let mut harness = open_with_tools(AppFolder::new(None), tools, 900.0, Arc::default());
    // Les emojis viennent d'une police de Windows, absente ici.
    let tofu = egui::MissingGlyphPolicy::Tofu;
    harness.ctx.set_missing_glyph_policy(tofu);
    click_tab(&mut harness, "Bloc-notes");
    click(&mut harness, "Nouvelle note");
    let press = |harness: &mut Harness<'_, App>| {
        harness.key_press_modifiers(egui::Modifiers::COMMAND, Key::Plus);
        harness.run_steps(4);
    };
    harness.get_by_role(Role::MultilineTextInput).click();
    harness.run_steps(4);
    press(&mut harness);
    assert_eq!(harness.state().store.values.zoom, 100);
    harness.get_by_label("110 %");
    harness.state_mut().view = View::Home;
    harness.run_steps(4);
    press(&mut harness);
    assert_eq!(harness.state().store.values.zoom, 110);
}

/// Des réglages qui ne sont pas ceux de départ.
const CHANGED: &str = r#"
theme = "light"
language = "fr"
log_enabled = false
log_days = 90
auto_update = true
update_interval = "hour"
on_update = "download"
zoom = 110

[tools.jwt]
history = false
keep_secrets = false
update_delay_ms = 1000

[tools.ansible_vault]
keep_password = false
max_text_kb = 25

[tools.trivy]
free_space_gb = 9
notifications = false

[tools.notepad]
short_block = "12_lines"
trash_kept = "always"
saves_notes = false

[tools.notepad.titles.h1]
bold = false
bar = false
"#;

// RG-753, RG-754 : après confirmation, tout revient au départ et le reste à l'ouverture suivante. Les durées ne
// sont pas raccourcies, et aucun fichier ne disparaît.
#[test]
fn all_settings_can_be_reset() {
    let folder = TestFolder::new();
    let app_folder = folder.app_folder();
    let file = folder.path().join("settings.toml");
    std::fs::write(&file, CHANGED).expect("fake settings");
    let old_log = Local::now().date_naive() - chrono::Days::new(60);
    let logs = folder.path().join(LOGS);
    std::fs::create_dir_all(&logs).expect("fake folder");
    let old_log = logs.join(format!("{old_log}.log"));
    std::fs::write(&old_log, "").expect("fake log");
    let themes = folder.path().join("session/themes");
    std::fs::create_dir_all(&themes).expect("fake folder");
    std::fs::write(themes.join("nuit.toml"), NativeTheme::Dark.source()).expect("fake theme");

    let open = || {
        let tools = |logger: &Arc<Logger>| tools::all(logger, &app_folder);
        open_with_tools(folder.app_folder(), tools, 900.0, Arc::default())
    };
    let read = || -> toml::Table {
        let text = std::fs::read_to_string(&file).expect("settings");
        toml::from_str(&text).expect("readable settings")
    };
    let mut harness = open();
    let before = harness.state().store.values.clone();
    open_section(&mut harness, "Données");
    click(&mut harness, "Réinitialiser…");
    click(&mut harness, "Annuler");
    assert_eq!(harness.state().store.values, before);

    click(&mut harness, "Réinitialiser…");
    click(&mut harness, "Réinitialiser");
    assert_eq!(harness.ctx.zoom_factor(), 1.0);
    let start = Settings {
        log_days: before.log_days,
        window: harness.state().store.values.window,
        tools: harness.state().store.values.tools.clone(),
        ..Settings::default()
    };
    assert_eq!(harness.state().store.values, start);
    let saved = read();
    let of = |tool: &str| saved["tools"][tool].clone();
    let jwt = of("jwt");
    assert!(jwt["history"].as_bool() == Some(true) && jwt["keep_secrets"].as_bool() == Some(true));
    assert_eq!(jwt["update_delay_ms"].as_integer(), Some(300));
    let vault = of("ansible_vault");
    assert_eq!(vault["keep_password"].as_bool(), Some(true));
    assert_eq!(vault["max_text_kb"].as_integer(), Some(1024));
    let trivy = of("trivy");
    assert_eq!(trivy["notifications"].as_bool(), Some(true));
    assert_ne!(trivy["free_space_gb"].as_integer(), Some(9));
    let notepad = of("notepad");
    assert_eq!(notepad["short_block"].as_str(), Some("20_lines"));
    assert_eq!(notepad["trash_kept"].as_str(), Some("always"));
    assert_eq!(notepad["titles"]["h1"]["bar"].as_bool(), Some(true));
    drop(harness);

    let harness = open();
    assert_eq!(harness.state().store.values.log_days, before.log_days);
    assert_eq!(harness.state().store.values.tools["notepad"], notepad);
    harness.state().logger.clean();
    assert!(old_log.exists() && themes.join("nuit.toml").exists());
}
