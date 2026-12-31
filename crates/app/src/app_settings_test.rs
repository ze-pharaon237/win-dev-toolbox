//! Le menu à gauche des Réglages et leurs blocs (ADR 0052, RG-490 à RG-494, RG-496). RG-495 : `app_notifications_test.rs`.

use eframe::egui::{Key, accesskit::Role, accesskit::Toggled};
use egui_kittest::{Harness, kittest::NodeT, kittest::Queryable};

use super::{
    app_test::{click, click_tab, fake_tools, open_section, open_with_tools},
    *,
};
use crate::{system::folder::folder_test::TestFolder, tools};

/// Un outil avec des réglages, assez longs pour défiler.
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
    fn show_settings(&mut self, ui: &mut egui::Ui, _language: Language) {
        for number in 0..60 {
            ui.label(format!("{} {number}", self.0));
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
        "Mises à jour",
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
        ("Mises à jour", "Recherche automatique"),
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
    let trivy: &[(&str, &[&str])] = &[
        (
            "Analyse",
            &[
                "Dépôts Maven pour les pom.xml",
                "Dépendances de développement",
                "Dépendances de test",
            ],
        ),
        ("Résultats", &["Version proposée", "Notifications"]),
        (
            "Trivy et ses bases",
            &["Version de Trivy", "Mise à jour des bases"],
        ),
        ("Espace disque", &["Espace libre à préserver"]),
    ];
    let notepad: &[(&str, &[&str])] = &[
        (
            "Enregistrement",
            &[
                "Enregistrer les notes automatiquement",
                "Enregistrer les fichiers automatiquement",
            ],
        ),
        (
            "Écriture",
            &[
                "Mettre en forme pendant la saisie",
                "Lignes affichées d'un bloc de code",
            ],
        ),
        (
            "Clavier",
            &[
                "Touche des raccourcis",
                "Déplacer avec les flèches haut et bas",
            ],
        ),
        (
            "Taille et mémoire",
            &[
                "Taille maximale d'une note",
                "Taille des onglets ouverts",
                "Conserver en mémoire les notes non enregistrées",
            ],
        ),
        (
            "Corbeille et dossier",
            &["Conserver les notes supprimées", "Dossier des notes"],
        ),
    ];
    for (section, blocks) in [("Trivy", trivy), ("Bloc-notes", notepad)] {
        open_section(&mut harness, section);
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
