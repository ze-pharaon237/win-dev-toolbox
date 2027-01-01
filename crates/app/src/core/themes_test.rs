use super::*;
use crate::test_bench::TestFolder;

const TEXT: Role = Role {
    section: "colors",
    key: "text",
};

fn folder_of(test: &TestFolder) -> PathBuf {
    test.path().join(SESSION).join(FOLDER)
}

fn write(test: &TestFolder, name: &str, content: &str) {
    let folder = folder_of(test);
    fs::create_dir_all(&folder).expect("themes folder created");
    fs::write(folder.join(name), content).expect("fake theme written");
}

fn files(test: &TestFolder) -> Vec<String> {
    let entries = fs::read_dir(folder_of(test)).expect("themes folder");
    let names = entries.map(|entry| entry.expect("an entry").file_name());
    let mut names: Vec<_> = names
        .map(|name| name.to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

fn create(themes: &mut Themes, name: &str, from: NativeTheme) -> String {
    let result = themes.create(name.to_owned(), from.base(), from.colors());
    result.expect("theme created")
}

fn ids(themes: &Themes) -> Vec<&str> {
    themes.list().iter().map(|theme| &*theme.id).collect()
}

fn color(themes: &Themes, id: &str) -> Rgb {
    let theme = themes.get(id).expect("a theme");
    theme.color(TEXT).expect("a color")
}

/// Choisit une couleur, puis la relâche.
fn pick(themes: &mut Themes, id: &str, rgb: Rgb) {
    let before = color(themes, id);
    themes.preview(id, TEXT, rgb);
    themes.keep(id, TEXT, before).expect("theme saved");
}

// RG-39 : `#rrggbb`, et rien d'autre.
#[test]
fn a_color_is_read_and_written() {
    assert_eq!(from_hex("#0a1BfF"), Some([10, 27, 255]));
    assert_eq!(to_hex([10, 27, 255]), "#0a1bff");
    for text in [
        "", "#", "0a1bff", "#0a1bf", "#0a1bfff", "#0a1bfg", "#+a1bff", "#é1bf",
    ] {
        assert_eq!(from_hex(text), None, "{text}");
    }
}

// RG-600 : les mêmes couleurs, dans le même ordre, dans tous les thèmes natifs.
#[test]
fn native_themes_have_the_same_roles() {
    let roles = |theme: NativeTheme| -> Vec<Role> {
        theme.colors().into_iter().map(|(role, _)| role).collect()
    };
    assert_eq!(roles(NativeTheme::Light).len(), 48);
    for theme in NativeTheme::ALL {
        assert_eq!(roles(theme), roles(NativeTheme::Light), "{theme:?}");
    }
}

// RG-600 : un export peut devenir un thème natif, avec ses commentaires.
#[test]
fn a_comment_after_a_color_is_ignored() {
    let source = "[colors]\ntext = \"#010203\" # Texte - \"principal\" = #ffffff\n# text = 1\n";
    assert_eq!(colors_in(source), [(TEXT, [1, 2, 3])]);
}

// RG-597, RG-609 : une copie de n'importe quel thème, retrouvée au lancement suivant.
#[test]
fn a_theme_is_a_copy_that_is_read_back() {
    let test = TestFolder::new();
    let mut themes = Themes::load(&test.app_folder());
    assert!(themes.list().is_empty());
    for (name, from) in ["Jour", "Nuit", "Minuit"].into_iter().zip(NativeTheme::ALL) {
        let id = create(&mut themes, name, from);
        assert_eq!(id, name);
        let theme = themes.get(&id).expect("a theme").clone();
        assert_eq!((theme.base, &theme.colors), (from.base(), &from.colors()));
        let copy = themes.create(format!("{name} bis"), theme.base, theme.colors);
        let copy = copy.expect("theme created");
        pick(&mut themes, &copy, [1, 2, 3]);
        // L'original ne change pas.
        assert_eq!(themes.get(&id).expect("a theme").colors, from.colors());
    }
    let read_back = Themes::load(&test.app_folder());
    assert_eq!(read_back.list(), themes.list());
    assert_eq!(color(&read_back, "Jour bis"), [1, 2, 3]);
}

// RG-595 : deux thèmes du même nom affiché, dans deux fichiers.
#[test]
fn two_themes_with_the_same_name_are_distinct() {
    let test = TestFolder::new();
    let mut themes = Themes::load(&test.app_folder());
    create(&mut themes, "Nuit", NativeTheme::Dark);
    let text = fs::read_to_string(folder_of(&test).join("Nuit.toml")).expect("a theme");
    write(&test, "autre.toml", &text);
    themes.reload();
    assert_eq!(ids(&themes), ["Nuit", "autre"]);
    pick(&mut themes, "autre", [9, 9, 9]);
    let themes = Themes::load(&test.app_folder());
    assert_eq!(color(&themes, "autre"), [9, 9, 9]);
    assert_ne!(color(&themes, "Nuit"), [9, 9, 9]);
}

// RG-597 : un nom de fichier que Windows accepte, et qui n'en écrase aucun autre.
#[test]
fn the_file_takes_an_allowed_and_free_name() {
    let test = TestFolder::new();
    write(&test, "Nuit.toml", "not toml");
    let mut themes = Themes::load(&test.app_folder());
    for (name, expected) in [
        ("Nuit", "Nuit-2"),
        ("a/b:c", "a-b-c"),
        ("...", "theme"),
        ("NUL", "theme-NUL"),
        ("com1.x", "theme-com1.x"),
        ("com", "com"),
        ("console", "console"),
    ] {
        assert_eq!(create(&mut themes, name, NativeTheme::Dark), expected);
        assert_eq!(themes.get(expected).expect("a theme").name, name);
    }
    let kept = fs::read_to_string(folder_of(&test).join("Nuit.toml"));
    assert_eq!(kept.expect("file still there"), "not toml");
}

// RG-597
#[test]
fn a_name_is_taken_whatever_its_case() {
    let test = TestFolder::new();
    let mut themes = Themes::load(&test.app_folder());
    create(&mut themes, "Été", NativeTheme::Light);
    assert!(themes.is_name_taken("éTÉ", None));
    assert!(!themes.is_name_taken("éTÉ", Some("Été")));
    assert!(!themes.is_name_taken("Hiver", None));
}

// RG-598 : le fichier garde son nom, et l'historique suit.
#[test]
fn renaming_only_changes_the_displayed_name() {
    let test = TestFolder::new();
    let mut themes = Themes::load(&test.app_folder());
    create(&mut themes, "b", NativeTheme::Dark);
    create(&mut themes, "c", NativeTheme::Dark);
    pick(&mut themes, "c", [1; 3]);
    let result = themes.rename("c", "A \"neuf\"".to_owned());
    result.expect("theme renamed");
    assert_eq!(ids(&themes), ["c", "b"]);
    assert_eq!(themes.history("c", TEXT).len(), 2);
    assert_eq!(files(&test), ["b.toml", "c.toml"]);
    let read_back = Themes::load(&test.app_folder());
    assert_eq!(read_back.get("c").expect("a theme").name, "A \"neuf\"");
}

// RG-599
#[test]
fn a_deleted_theme_loses_its_file_and_its_history() {
    let test = TestFolder::new();
    let mut themes = Themes::load(&test.app_folder());
    for name in ["a", "b", "c"] {
        create(&mut themes, name, NativeTheme::Dark);
        pick(&mut themes, name, [1; 3]);
    }
    themes.delete("a").expect("theme deleted");
    // Déjà supprimé à la main.
    fs::remove_file(folder_of(&test).join("b.toml")).expect("file removed");
    themes.delete("b").expect("theme deleted");
    assert_eq!(ids(&themes), ["c"]);
    assert_eq!(files(&test), ["c.toml"]);
    assert!(themes.history("a", TEXT).is_empty());
    assert!(!themes.history("c", TEXT).is_empty());
}

// RG-606 : la plus récente en haut, sans doublon, celle de départ comprise, et 30 au plus.
#[test]
fn a_color_keeps_its_latest_values() {
    let test = TestFolder::new();
    let mut themes = Themes::load(&test.app_folder());
    for name in ["a", "b"] {
        create(&mut themes, name, NativeTheme::Dark);
    }
    let start = color(&themes, "a");
    assert!(themes.history("a", TEXT).is_empty());
    pick(&mut themes, "a", [1; 3]);
    pick(&mut themes, "a", [2; 3]);
    assert_eq!(themes.history("a", TEXT), [[2; 3], [1; 3], start]);
    // Une ancienne valeur remise remonte.
    pick(&mut themes, "a", start);
    assert_eq!(themes.history("a", TEXT), [start, [2; 3], [1; 3]]);
    // Un aperçu seul n'y entre pas.
    themes.preview("a", TEXT, [7; 3]);
    assert_eq!(themes.history("a", TEXT).len(), 3);
    for value in 10..60 {
        pick(&mut themes, "a", [value; 3]);
    }
    let history = themes.history("a", TEXT);
    assert_eq!((history.len(), history[0]), (30, [59; 3]));
    // Ni l'autre thème, ni une autre couleur. Rien après un redémarrage.
    let other = Role {
        section: "colors",
        key: "accent",
    };
    assert!(themes.history("b", TEXT).is_empty());
    assert!(themes.history("a", other).is_empty());
    let themes = Themes::load(&test.app_folder());
    assert!(themes.history("a", TEXT).is_empty());
}

// RG-609 : une couleur absente prend celle du thème natif, et l'enregistrement complète le fichier.
#[test]
fn a_missing_color_comes_from_the_native_theme() {
    let test = TestFolder::new();
    write(
        &test,
        "vieux.toml",
        "schema = 1\nname = \"Vieux\"\nbase = \"light\"\n[colors]\nsurface = \"#010203\"\nborder = \"#040506\"\n",
    );
    let mut themes = Themes::load(&test.app_folder());
    let theme = themes.get("vieux").expect("a theme");
    let find = |section, key| theme.color(Role { section, key });
    let light = NativeTheme::Light.colors();
    let native = light.iter().find(|(role, _)| *role == TEXT);
    assert_eq!(theme.color(TEXT), native.map(|(_, rgb)| *rgb));
    assert_eq!(find("colors", "surface"), Some([1, 2, 3]));
    // RG-616 : les accordéons gardent l'aspect qu'ils avaient avec ce thème.
    assert_eq!(find("accordion", "nested_fill"), Some([1, 2, 3]));
    assert_eq!(find("accordion", "edge"), Some([4, 5, 6]));
    pick(&mut themes, "vieux", [1; 3]);
    let text = fs::read_to_string(folder_of(&test).join("vieux.toml")).expect("a theme");
    assert!(text.contains("[trivy]"));
}

// RG-610, RG-617 : fichier ajouté, modifié, abîmé puis retiré à la main. Un fichier illisible reste tel quel.
#[test]
fn reloading_follows_the_files() {
    let test = TestFolder::new();
    let mut themes = Themes::load(&test.app_folder());
    create(&mut themes, "a", NativeTheme::Dark);
    pick(&mut themes, "a", [1; 3]);
    let text = fs::read_to_string(folder_of(&test).join("a.toml")).expect("a theme");
    write(&test, "a.toml", &text.replace("#010101", "#020202"));
    write(&test, "b.toml", &text);
    write(&test, "notes.txt", "not a theme");
    themes.reload();
    assert_eq!(ids(&themes), ["a", "b"]);
    assert_eq!(color(&themes, "a"), [2; 3]);
    assert_eq!(themes.history("a", TEXT).len(), 2);

    let too_recent = text.replace("schema = 1", "schema = 2");
    let huge = format!("{text}#{}", "x".repeat(70_000));
    let broken = [
        ("a.toml", "not toml"),
        ("c.toml", &*too_recent),
        ("d.toml", &*huge),
        ("e.toml", "schema = 1\nname = \"e\"\nbase = \"grey\""),
    ];
    for (name, content) in broken {
        write(&test, name, content);
    }
    themes.reload();
    assert_eq!(ids(&themes), ["b"]);
    assert_eq!(
        themes.unreadable(),
        ["a.toml", "c.toml", "d.toml", "e.toml"]
    );
    for (name, content) in broken {
        let kept = fs::read_to_string(folder_of(&test).join(name));
        assert_eq!(kept.expect("file still there"), content);
    }
    fs::remove_file(folder_of(&test).join("b.toml")).expect("file removed");
    themes.reload();
    assert!(themes.list().is_empty());
}

// RG-611 : dossier non modifiable, les thèmes sont lus mais rien n'est écrit.
#[test]
fn a_read_only_folder_is_read_but_not_written() {
    let test = TestFolder::new();
    create(
        &mut Themes::load(&test.app_folder()),
        "a",
        NativeTheme::Dark,
    );
    test.set_read_only(true);
    let mut themes = Themes::load(&test.app_folder());
    test.set_read_only(false);
    assert!(!themes.can_save());
    let before = color(&themes, "a");
    pick(&mut themes, "a", [1; 3]);
    let read_back = Themes::load(&test.app_folder());
    assert_eq!(color(&read_back, "a"), before);
}

// Disque plein ou fichier bloqué : un thème qui n'est pas enregistré n'est pas montré.
#[test]
fn a_failed_save_leaves_the_list_as_it_was() {
    let test = TestFolder::new();
    let mut themes = Themes::load(&test.app_folder());
    create(&mut themes, "a", NativeTheme::Dark);
    fs::remove_dir_all(test.path().join(CACHE)).expect("cache removed");
    fs::write(test.path().join(CACHE), "").expect("fake file written");
    let base = ThemeChoice::Dark;
    let failed = themes.create("b".to_owned(), base, NativeTheme::Dark.colors());
    assert!(failed.is_err());
    assert!(themes.rename("a", "z".to_owned()).is_err());
    assert_eq!(ids(&themes), ["a"]);
    assert_eq!(themes.get("a").expect("a theme").name, "a");
}
