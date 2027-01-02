//! Les thèmes dans les Réglages (evol-0009) : la liste, les fichiers et les couleurs. Leurs règles sont dans
//! `core/themes_test.rs`.

use std::{fs, path::PathBuf, thread, time::Duration};

use eframe::egui::{Key, Theme, accesskit::Role};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};

use super::{
    app_test::{click, is_selected, open_section, open_tab, open_with_tools, tabs},
    *,
};
use crate::{
    core::{
        theme_import,
        themes::{Rgb, Role as ColorRole},
    },
    test_bench::TestFolder,
    tools,
    ui::pages::settings_page::{colors_tab, rubrics},
};

const TEXT: ColorRole = ColorRole {
    section: "colors",
    key: "text",
};
const PLUS: &str = "Créer un thème personnalisé";
const MISSING: &str = "Le thème actif est absent";

/// Toute l'appli, avec ses vrais outils, sur Apparence.
fn open(folder: &TestFolder) -> Harness<'static, App> {
    let app_folder = folder.app_folder();
    let tools = |logger: &Arc<Logger>| tools::all(logger, &app_folder);
    let mut harness = open_with_tools(folder.app_folder(), tools, 1100.0, Arc::default());
    open_section(&mut harness, "Apparence");
    harness
}

fn themes_folder(folder: &TestFolder) -> PathBuf {
    folder.path().join("session").join("themes")
}

fn names(harness: &Harness<'_, App>) -> Vec<String> {
    let themes = harness.state().themes.themes.list();
    themes.iter().map(|theme| theme.name.clone()).collect()
}

fn active(harness: &Harness<'_, App>) -> Option<String> {
    harness.state().store.values.custom_theme.clone()
}

fn color(harness: &Harness<'_, App>, id: &str) -> Rgb {
    let theme = harness.state().themes.themes.get(id).expect("a theme");
    theme.color(TEXT).expect("a color")
}

fn shows(harness: &Harness<'_, App>, part: &str) -> bool {
    let label = |node: &egui_kittest::Node<'_>| {
        let node = node.accesskit_node();
        node.label().or_else(|| node.value()).unwrap_or_default()
    };
    let mut nodes = harness.get_all_by_role(Role::Label);
    nodes.any(|node| label(&node).contains(part))
}

fn is_enabled(harness: &Harness<'_, App>, button: &str) -> bool {
    let button = harness.get_by_role_and_label(Role::Button, button);
    !button.accesskit_node().is_disabled()
}

fn click_button(harness: &mut Harness<'_, App>, name: &str) {
    let buttons = harness.get_all_by_role_and_label(Role::Button, name);
    // Celui d'une fenêtre est dessiné après ceux de la page.
    buttons.last().expect("a button").click();
    harness.run();
}

fn type_in(harness: &mut Harness<'_, App>, field: &str, text: &str) {
    let find = |harness: &Harness<'_, App>| {
        let fields = harness.get_all_by_role_and_label(Role::TextInput, field);
        fields.last().expect("a field").rect().center()
    };
    let nodes = harness.get_all_by_role_and_label(Role::TextInput, field);
    nodes.last().expect("a field").scroll_to_me();
    harness.run();
    let at = find(harness);
    harness.hover_at(at);
    for pressed in [true, false] {
        harness.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    harness.run();
    harness.key_press_modifiers(egui::Modifiers::COMMAND, Key::A);
    harness.event(egui::Event::Text(text.to_owned()));
    harness.run();
}

/// « + », le nom, puis `Entrée`.
pub fn create(harness: &mut Harness<'_, App>, name: &str) {
    click(harness, PLUS);
    type_in(harness, "Nom du thème", name);
    harness.key_press(Key::Enter);
    harness.run();
}

/// La réponse du thread qui lit ou écrit le fichier.
fn wait(harness: &mut Harness<'_, App>, is_reached: impl Fn(&Harness<'_, App>) -> bool) {
    for _ in 0..5000 {
        harness.run_steps(1);
        if is_reached(harness) {
            harness.run();
            return;
        }
        thread::sleep(Duration::from_millis(1));
    }
    panic!("no answer");
}

fn import(harness: &mut Harness<'_, App>, file: PathBuf) {
    let ctx = harness.ctx.clone();
    let themes = &mut harness.state_mut().themes;
    themes.start_import(&ctx, move || Some(file));
}

fn choose_in_menu(harness: &mut Harness<'_, App>, theme: &str, item: &str) {
    click(harness, &format!("Options de « {theme} »"));
    click_button(harness, item);
}

// RG-594, RG-595 : « Sombre 2 » est un thème natif, retrouvé au lancement suivant.
#[test]
fn the_second_dark_theme_is_native() {
    let folder = TestFolder::new();
    let mut harness = open(&folder);
    let fill = |harness: &Harness<'_, App>| harness.ctx.global_style().visuals.panel_fill;
    click(&mut harness, "Sombre");
    let dark = fill(&harness);
    click(&mut harness, "Sombre 2");
    assert!(is_selected(&harness, "Sombre 2") && !is_selected(&harness, "Sombre"));
    assert_eq!(harness.ctx.theme(), Theme::Dark);
    assert_ne!(fill(&harness), dark);
    // RG-601 : ses couleurs ne se changent pas.
    assert!(!shows(&harness, "Couleurs de"));
    drop(harness);
    let mut harness = open(&folder);
    assert!(is_selected(&harness, "Sombre 2"));
    click(&mut harness, "Sombre");
    assert_eq!(fill(&harness), dark);
}

// RG-597, RG-601 à RG-603 : la copie devient active, et ses couleurs s'affichent dans chaque rubrique.
#[test]
fn a_new_theme_copies_the_active_one() {
    let folder = TestFolder::new();
    let mut harness = open(&folder);
    let colored = ["JWT", "Ansible Vault", "Trivy", "Bloc-notes"];
    click(&mut harness, "Sombre 2");
    for section in colored {
        open_section(&mut harness, section);
        assert!(!shows(&harness, "Couleurs de"), "{section}");
    }
    open_section(&mut harness, "Apparence");
    create(&mut harness, "Nuit");
    assert_eq!(active(&harness).as_deref(), Some("Nuit"));
    assert!(is_selected(&harness, "Nuit") && !is_selected(&harness, "Sombre 2"));
    let theme = harness.state().themes.themes.get("Nuit").expect("a theme");
    assert_eq!(theme.colors, NativeTheme::Dark2.colors());
    // RG-707 : les couleurs ont leur onglet, dans chaque rubrique qui en a.
    assert!(!shows(&harness, "Coloration du code"));
    open_tab(&mut harness, "Couleurs");
    assert!(shows(&harness, "Coloration du code"));
    for section in ["Apparence"].into_iter().chain(colored) {
        open_section(&mut harness, section);
        open_tab(&mut harness, "Couleurs");
        assert!(shows(&harness, "Couleurs de « Nuit »"), "{section}");
    }
    open_section(&mut harness, "Journal");
    assert!(!shows(&harness, "Couleurs de"));
    drop(harness);
    let harness = open(&folder);
    assert!(is_selected(&harness, "Nuit"));
}

// RG-597 : un nom obligatoire, et différent des autres, thèmes natifs compris.
#[test]
fn a_name_must_be_new() {
    let folder = TestFolder::new();
    let mut harness = open(&folder);
    create(&mut harness, "Nuit");
    click(&mut harness, PLUS);
    assert!(!is_enabled(&harness, "Créer"));
    for name in ["  ", "nuit", "clair", "Sombre 2"] {
        type_in(&mut harness, "Nom du thème", name);
        assert!(!is_enabled(&harness, "Créer"), "{name}");
        assert_eq!(shows(&harness, "déjà utilisé"), !name.trim().is_empty());
        harness.key_press(Key::Enter);
        harness.run();
        assert_eq!(names(&harness), ["Nuit"], "{name}");
    }
    type_in(&mut harness, "Nom du thème", "Autre");
    click_button(&mut harness, "Créer");
    assert_eq!(names(&harness), ["Autre", "Nuit"]);
    // `Échap` ne crée rien.
    click(&mut harness, PLUS);
    harness.key_press(Key::Escape);
    harness.run();
    assert!(harness.query_by_label("Nom du thème").is_none());
    assert_eq!(names(&harness).len(), 2);
}

// RG-604 à RG-607 : un code saisi s'applique et s'enregistre. L'historique remet la valeur de départ.
#[test]
fn a_typed_color_applies_and_can_be_put_back() {
    let folder = TestFolder::new();
    let mut harness = open(&folder);
    click(&mut harness, "Sombre");
    create(&mut harness, "Nuit");
    open_tab(&mut harness, "Couleurs");
    let start = color(&harness, "Nuit");
    assert!(!is_enabled(&harness, "Valeurs précédentes de « Texte »"));
    assert!(!shows(&harness, "Peu lisible"));
    let surface = NativeTheme::Dark.colors()[1].1;
    for (typed, expected) in [("rouge", start), ("#1f2229", surface)] {
        type_in(&mut harness, "Texte", typed);
        harness.key_press(Key::Enter);
        harness.run();
        assert_eq!(color(&harness, "Nuit"), expected, "{typed}");
    }
    let shown = harness.ctx.global_style().visuals.text_color();
    assert_eq!(shown, theme::color(surface));
    assert!(shows(&harness, "Peu lisible sur : Fond, Surface"));
    let saved = Themes::load(&folder.app_folder());
    let saved = saved.get("Nuit").and_then(|theme| theme.color(TEXT));
    assert_eq!(saved, Some(surface));

    click(&mut harness, "Valeurs précédentes de « Texte »");
    click_button(&mut harness, "#e6e8ec");
    assert_eq!(color(&harness, "Nuit"), start);
    assert!(!shows(&harness, "Peu lisible"));
}

// RG-741 : chaque couleur d'un thème se règle dans un groupe, et un seul.
#[test]
fn every_color_is_in_one_group() {
    let folder = TestFolder::new();
    let harness = open(&folder);
    for language in Language::ALL {
        let of_tools = harness.state().tools.iter();
        let of_tools = of_tools.flat_map(|tool| tool.color_groups(language));
        let groups = colors_tab::app_groups(language).into_iter().chain(of_tools);
        let mut grouped: Vec<ColorRole> = Vec::new();
        for group in groups {
            assert!(!group.title.is_empty());
            grouped.extend(group.colors);
        }
        for (role, _) in NativeTheme::Dark.colors() {
            let count = grouped.iter().filter(|it| **it == role).count();
            assert_eq!(count, 1, "{role:?}");
        }
        assert_eq!(grouped.len(), NativeTheme::Dark.colors().len());
    }
}

// RG-706, RG-707, RG-709 : sans thème personnalisé, plus d'onglet « Couleurs », et jamais de page vide.
#[test]
fn the_colors_tab_follows_the_theme() {
    let folder = TestFolder::new();
    let mut harness = open(&folder);
    click(&mut harness, "Sombre");
    let names = |harness: &Harness<'_, App>| -> Vec<String> {
        tabs(harness).into_iter().map(|tab| tab.0).collect()
    };
    let sections: [(&str, &[&str]); 8] = [
        ("Apparence", &[]),
        ("Journal", &[]),
        ("Données", &[]),
        ("À propos", &[]),
        ("JWT", &[]),
        ("Ansible Vault", &[]),
        ("Trivy", &["Scan", "Bases et espace"]),
        ("Bloc-notes", &["Écriture", "Styles", "Fichiers"]),
    ];
    for (section, expected) in sections {
        open_section(&mut harness, section);
        assert_eq!(names(&harness), expected, "{section}");
    }
    open_section(&mut harness, "Apparence");
    create(&mut harness, "Nuit");
    for (section, native) in sections {
        open_section(&mut harness, section);
        let expected = match (section, native) {
            ("Journal" | "Données" | "À propos", _) => Vec::new(),
            (_, []) => vec!["Général", "Couleurs"],
            (_, native) => [native, &["Couleurs"]].concat(),
        };
        assert_eq!(names(&harness), expected, "{section}");
    }
    open_tab(&mut harness, "Couleurs");
    assert!(shows(&harness, "Couleurs de « Nuit »"));
    open_section(&mut harness, "Apparence");
    click(&mut harness, "Clair");
    open_section(&mut harness, "Bloc-notes");
    assert_eq!(tabs(&harness)[0], ("Écriture".to_owned(), true));
    assert!(shows(&harness, "Touche des raccourcis"));
}

// RG-608 : le même surlignage au départ, puis chacun le sien.
#[test]
fn a_tool_color_is_only_used_by_its_tool() {
    let folder = TestFolder::new();
    let mut harness = open(&folder);
    create(&mut harness, "Nuit");
    let colors = |harness: &Harness<'_, App>| {
        let visuals = &harness.ctx.global_style().visuals;
        (
            theme::tool_color(visuals, tools::notepad::themes::YELLOW_MARK),
            theme::tool_color(visuals, tools::trivy::themes::FOUND),
        )
    };
    let (yellow, found) = colors(&harness);
    assert_eq!(yellow, found);
    let [first, second] = [[1, 2, 3], [4, 5, 6]].map(theme::color);
    for (tool, section, key, typed, expected) in [
        (
            "Bloc-notes",
            "highlights",
            "yellow",
            "#010203",
            (first, found),
        ),
        ("Trivy", "trivy", "found", "#040506", (first, second)),
    ] {
        open_section(&mut harness, tool);
        open_tab(&mut harness, "Couleurs");
        let role = ColorRole { section, key };
        let tools = harness.state().tools.iter();
        let mut texts = tools.filter_map(|it| it.theme_colors(Language::French)?.of(role));
        let field = texts.next().expect("a name").name.clone();
        type_in(&mut harness, &field, typed);
        harness.key_press(Key::Enter);
        harness.run();
        assert_eq!(colors(&harness), expected, "{tool}");
    }
}

// RG-598 : un autre nom, sans changer de thème ni de fichier.
#[test]
fn a_theme_can_be_renamed() {
    let folder = TestFolder::new();
    let mut harness = open(&folder);
    create(&mut harness, "Nuit");
    choose_in_menu(&mut harness, "Nuit", "Renommer");
    // Son propre nom est permis.
    assert!(!shows(&harness, "déjà utilisé"));
    type_in(&mut harness, "Nom du thème", "Minuit");
    click_button(&mut harness, "Renommer");
    assert_eq!(names(&harness), ["Minuit"]);
    assert_eq!(active(&harness).as_deref(), Some("Nuit"));
    assert!(themes_folder(&folder).join("Nuit.toml").exists());
}

// RG-599 : jamais le thème actif, et seulement après une confirmation.
#[test]
fn only_another_theme_can_be_deleted() {
    let folder = TestFolder::new();
    let mut harness = open(&folder);
    create(&mut harness, "Nuit");
    click(&mut harness, "Options de « Nuit »");
    assert!(!is_enabled(&harness, "Supprimer"));
    harness.key_press(Key::Escape);
    harness.run();
    click(&mut harness, "Clair");
    for (answer, count) in [("Annuler", 1), ("Supprimer", 0)] {
        choose_in_menu(&mut harness, "Nuit", "Supprimer");
        assert!(shows(&harness, "« Nuit » et son fichier"));
        assert_eq!(names(&harness).len(), 1);
        click_button(&mut harness, answer);
        assert_eq!(names(&harness).len(), count, "{answer}");
    }
    assert!(!themes_folder(&folder).join("Nuit.toml").exists());
}

// RG-600, RG-612, RG-614 : exporté, puis importé sous un autre nom, puisque le sien est pris.
#[test]
fn an_exported_theme_is_imported_under_a_new_name() {
    let folder = TestFolder::new();
    let mut harness = open(&folder);
    // Un thème natif ne s'exporte pas.
    let export = format!("{} Exporter…", egui_phosphor::regular::UPLOAD_SIMPLE);
    assert!(!is_enabled(&harness, &export));
    create(&mut harness, "Nuit");
    assert!(is_enabled(&harness, &export));
    let theme = harness.state().themes.themes.get("Nuit").cloned();
    let theme = theme.expect("a theme");
    let file = folder.path().join("export.toml");
    let (ctx, target) = (harness.ctx.clone(), file.clone());
    let content = theme.to_commented_toml(&rubrics(&harness.state().tools, Language::French));
    let themes = &mut harness.state_mut().themes;
    themes.start_export(&ctx, content.clone(), move || Some(target));
    wait(&mut harness, |it| shows(it, "Thème exporté : export.toml"));
    assert!(file.exists());

    click(&mut harness, "Clair");
    import(&mut harness, file.clone());
    wait(&mut harness, |it| {
        it.query_by_label("Nom du thème").is_some()
    });
    assert!(shows(&harness, "déjà utilisé"));
    assert_eq!(names(&harness), ["Nuit"]);
    type_in(&mut harness, "Nom du thème", "Reçu");
    click_button(&mut harness, "Importer");
    assert_eq!(active(&harness).as_deref(), Some("Reçu"));
    let imported = harness.state().themes.themes.get("Reçu").expect("a theme");
    assert_eq!(
        (imported.base, &imported.colors),
        (theme.base, &theme.colors)
    );
    let kept = fs::read_to_string(file).expect("the file is still there");
    assert_eq!(kept, content);
}

// RG-600 : dans les deux langues, chaque couleur a son commentaire, et le fichier se relit à l'identique.
#[test]
fn an_exported_theme_explains_each_color() {
    let folder = TestFolder::new();
    let mut harness = open(&folder);
    create(&mut harness, "Nuit");
    let state = harness.state();
    let theme = state.themes.themes.get("Nuit").expect("a theme");
    for (language, expected) in [
        (
            Language::French,
            [
                "\n# Apparence\n[colors]\n",
                " # Fond - Derrière les pages et la barre de titre\n",
                "\n# JWT\n[token]\n",
                " # En-tête - La première partie du token\n",
            ],
        ),
        (
            Language::English,
            [
                "\n# Appearance\n[colors]\n",
                "\n# Notepad\n[text_colors]\n",
                "\n# JWT\n[token]\n",
                "\n# Trivy\n[severity]\n",
            ],
        ),
    ] {
        let text = theme.to_commented_toml(&rubrics(&state.tools, language));
        for part in expected {
            assert!(text.contains(part), "{part}");
        }
        let colors = text.lines().filter(|line| line.contains(" = \"#"));
        let (with, without): (Vec<_>, Vec<_>) = colors.partition(|line| line.contains("\" # "));
        assert_eq!((with.len(), without), (theme.colors.len(), Vec::new()));
        let read_back = theme_import::read(&text).expect("a valid theme");
        assert_eq!(read_back.name, theme.name);
        assert_eq!(read_back.colors, theme.colors);
    }
}

// RG-612, RG-613 : rien n'est créé, et le message donne la ligne sans citer le fichier.
#[test]
fn a_wrong_file_is_refused_with_an_explanation() {
    let folder = TestFolder::new();
    let mut harness = open(&folder);
    let source = NativeTheme::Dark.source();
    let file = folder.path().join("a.toml");
    let line = 1 + source
        .lines()
        .position(|line| line == "[colors]")
        .expect("a section");
    let huge = "#".repeat(70_000);
    for (content, expected) in [
        (
            source.replace("[colors]", "secret = 1\n[colors]"),
            format!("Ligne {line} : la clé est inconnue"),
        ),
        (
            source.replace("schema = 1", "schema = 0"),
            "Version obsolète : le fichier est en version 0, l'application utilise la version 1"
                .to_owned(),
        ),
        (
            source.replace("schema = 1", "schema = 9"),
            "Version incompatible : le fichier est en version 9".to_owned(),
        ),
        (
            source.replace("base = \"dark\"\n", ""),
            "La clé « base » est absente".to_owned(),
        ),
        (huge, "trop volumineux".to_owned()),
    ] {
        fs::write(&file, content).expect("fake theme written");
        import(&mut harness, file.clone());
        wait(&mut harness, |it| shows(it, &expected));
        assert!(!shows(&harness, "secret"));
        assert!(names(&harness).is_empty());
        assert!(harness.query_by_label("Nom du thème").is_none());
    }
    import(&mut harness, folder.path().join("absent.toml"));
    wait(&mut harness, |it| shows(it, "ne peut pas être lu"));
    // Une fenêtre fermée sans choix efface le message, et rien d'autre.
    let ctx = harness.ctx.clone();
    harness.state_mut().themes.start_import(&ctx, || None);
    wait(&mut harness, |it| !shows(it, "Thème non importé"));
    let logs = folder.path().join(folder::LOGS);
    for log in fs::read_dir(logs).into_iter().flatten().flatten() {
        let log = fs::read_to_string(log.path()).expect("a readable log");
        assert!(!log.contains("secret") && !log.contains("a.toml"));
    }
}

#[test]
fn a_failed_export_is_announced() {
    let folder = TestFolder::new();
    let mut harness = open(&folder);
    create(&mut harness, "Nuit");
    let theme = harness.state().themes.themes.get("Nuit").cloned();
    // Un fichier à la place du dossier.
    let blocked = folder.path().join("fichier");
    fs::write(&blocked, "").expect("fake file written");
    let ctx = harness.ctx.clone();
    let themes = &mut harness.state_mut().themes;
    let theme = theme.expect("a theme");
    themes.start_export(&ctx, theme.to_toml(), move || Some(blocked.join("a.toml")));
    wait(&mut harness, |it| shows(it, "n'a pas pu être exporté"));
    assert!(!shows(&harness, "Thème exporté"));
}

// RG-610 : au démarrage, le thème de Windows, et le bandeau jusqu'au choix d'un autre.
#[test]
fn a_missing_active_theme_is_announced() {
    let folder = TestFolder::new();
    for content in [None, Some("not toml")] {
        let mut harness = open(&folder);
        create(&mut harness, "Nuit");
        drop(harness);
        let file = themes_folder(&folder).join("Nuit.toml");
        match content {
            None => fs::remove_file(&file).expect("file removed"),
            Some(content) => fs::write(&file, content).expect("file broken"),
        }
        let mut harness = open(&folder);
        assert!(shows(&harness, MISSING));
        assert_eq!(harness.state().store.values.theme, None);
        assert_eq!(active(&harness), None);
        assert_eq!(shows(&harness, "Nuit.toml"), content.is_some());
        click(&mut harness, "Clair");
        assert!(!shows(&harness, MISSING));
    }
}

// RG-610, RG-617 : « Actualiser » applique un fichier modifié à la main, et annonce un thème actif disparu.
#[test]
fn reloading_applies_the_files() {
    let folder = TestFolder::new();
    let mut harness = open(&folder);
    create(&mut harness, "Nuit");
    let file = themes_folder(&folder).join("Nuit.toml");
    let theme = harness.state().themes.themes.get("Nuit").expect("a theme");
    let old = crate::core::themes::to_hex(color(&harness, "Nuit"));
    let text = theme.to_toml();
    let changed = text.replacen(&format!("text = \"{old}\""), "text = \"#010203\"", 1);
    assert_ne!(changed, text);
    fs::write(&file, changed).expect("file changed");
    let reload = format!("{} Actualiser", egui_phosphor::regular::ARROWS_CLOCKWISE);
    click(&mut harness, &reload);
    let shown = harness.ctx.global_style().visuals.text_color();
    assert_eq!(shown, theme::color([1, 2, 3]));
    assert!(!shows(&harness, MISSING));

    fs::remove_file(&file).expect("file removed");
    click(&mut harness, &reload);
    assert!(shows(&harness, MISSING));
    assert_eq!((active(&harness), names(&harness).len()), (None, 0));
}

// RG-611 : ni « + », ni « Importer ». Les thèmes restent utilisables.
#[test]
fn a_read_only_folder_allows_no_new_theme() {
    let folder = TestFolder::new();
    let mut harness = open(&folder);
    create(&mut harness, "Nuit");
    drop(harness);
    folder.set_read_only(true);
    let harness = open(&folder);
    folder.set_read_only(false);
    let import = format!("{} Importer…", egui_phosphor::regular::DOWNLOAD_SIMPLE);
    assert!(!is_enabled(&harness, PLUS) && !is_enabled(&harness, &import));
    assert!(is_selected(&harness, "Nuit"));
    assert!(!shows(&harness, MISSING));
}

// RG-04, F-20 : à la taille minimale, dans les deux langues, rien ne dépasse de la page.
#[test]
fn the_theme_page_fits_the_smallest_window() {
    let folder = TestFolder::new();
    let mut harness = open(&folder);
    create(&mut harness, &"W".repeat(40));
    harness.set_size(egui::vec2(900.0, 600.0));
    for (language, names) in [
        ("Français", ["Couleurs", "Général"]),
        ("English", ["Colors", "General"]),
    ] {
        click(&mut harness, language);
        for (tab, role) in names.into_iter().zip([Role::TextInput, Role::Button]) {
            open_tab(&mut harness, tab);
            let page = harness.ctx.content_rect();
            for node in harness.get_all_by_role(role) {
                let rect = node.rect();
                assert!(rect.right() <= page.right(), "{language} {rect:?}");
            }
        }
    }
}
