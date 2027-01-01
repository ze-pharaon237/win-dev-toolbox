use super::*;
use crate::core::themes::CustomTheme;

fn theme() -> CustomTheme {
    let mut colors = NativeTheme::Dark2.colors();
    colors[3].1 = [1, 2, 3];
    CustomTheme {
        id: "nuit".to_owned(),
        name: "Nuit \"d'été\"".to_owned(),
        base: ThemeChoice::Dark,
        colors,
    }
}

/// La ligne de ce texte, à partir de 1.
fn line_of(source: &str, part: &str) -> usize {
    let at = source.lines().position(|line| line.contains(part));
    1 + at.expect("a line")
}

/// Le problème trouvé après ce changement.
fn problem(from: &str, to: &str) -> (ImportProblem, String) {
    let source = theme().to_toml();
    let broken = source.replacen(from, to, 1);
    assert_ne!(broken, source, "{from}");
    (read(&broken).expect_err(to), broken)
}

// RG-600, RG-612 : un thème exporté puis importé donne les mêmes couleurs. Un thème natif aussi.
#[test]
fn an_exported_theme_can_be_imported() {
    let theme = theme();
    let read_back = read(&theme.to_toml()).expect("a valid theme");
    assert_eq!(read_back.name, theme.name);
    assert_eq!(
        (read_back.base, &read_back.colors),
        (theme.base, &theme.colors)
    );
    for native in NativeTheme::ALL {
        let imported = read(&native.source()).expect("a valid theme");
        assert_eq!(imported.base, native.base());
        assert_eq!(imported.colors, native.colors());
    }
    // Avec les retours à la ligne et la marque invisible du Bloc-notes de Windows.
    let windows = format!("\u{feff}{}", theme.to_toml().replace('\n', "\r\n"));
    assert_eq!(read(&windows), Ok(read_back));
}

// RG-628 : un thème exporté par la 0.35.0, où les sections étaient dans un autre ordre. C'est « Sombre 2 »,
// dont trois couleurs ont changé.
#[test]
fn a_theme_exported_by_an_older_version_can_be_imported() {
    let read_back = read(include_str!("../../themes/old/0.35.0.toml")).expect("a valid theme");
    let mut expected = NativeTheme::Dark2.colors();
    for (section, key, rgb) in [
        ("colors", "text", [1, 2, 3]),
        ("accordion", "fill", [4, 5, 6]),
        ("trivy", "found", [7, 8, 9]),
    ] {
        let role = Role { section, key };
        let color = expected.iter_mut().find(|(it, _)| *it == role);
        color.expect("a color").1 = rgb;
    }
    assert_eq!(read_back.colors, expected);
    assert_eq!(read_back.name, "Nuit");
}

// RG-612, RG-613 : chaque erreur, avec sa ligne.
#[test]
fn each_mistake_is_refused_with_its_line() {
    let color = "text = \"#010203\"";
    for (from, to) in [
        (color, "text = "),
        (color, "text \"#010203\""),
        // En double.
        (color, "text = \"#010203\"\ntext = \"#010203\""),
        ("[highlights]", "[highlights"),
    ] {
        let (found, broken) = problem(from, to);
        let ImportProblem::NotToml { line } = found else {
            panic!("{to}: {found:?}");
        };
        let expected = line_of(&broken, to.lines().last().expect("a line"));
        assert!((expected..=expected + 1).contains(&line), "{to}: {line}");
    }
    for value in [
        "\"blue\"",
        "\"#fff\"",
        "\"#01020g\"",
        "\"010203\"",
        "12",
        "[1]",
    ] {
        let to = format!("text = {value}");
        let (found, broken) = problem(color, &to);
        let line = line_of(&broken, &to);
        assert_eq!(found, ImportProblem::WrongColor { line }, "{value}");
    }
    for (from, to) in [
        (color, "text = \"#010203\"\nsecret = \"#000000\""),
        ("[colors]", "secret = 1\n[colors]"),
        ("[highlights]", "[secret]\na = \"#000000\"\n[highlights]"),
    ] {
        let (found, broken) = problem(from, to);
        let line = line_of(&broken, "secret");
        assert_eq!(found, ImportProblem::UnknownKey { line }, "{to}");
        // RG-613 : la clé inconnue n'est pas citée.
        assert!(!format!("{found:?}").contains("secret"));
    }
    let name = "name = \"Nuit \\\"d'été\\\"\"";
    let source = theme().to_toml();
    let name = if source.contains(name) {
        name.to_owned()
    } else {
        source.lines().nth(1).expect("the name").to_owned()
    };
    let too_long = format!("name = \"{}\"", "a".repeat(MAX_NAME + 1));
    for (from, to) in [
        ("base = \"dark\"", "base = \"grey\""),
        ("base = \"dark\"", "base = 1"),
        ("schema = 1", "schema = \"1\""),
        (&*name, "name = \"  \""),
        (&*name, "name = \"a\\nb\""),
        (&*name, "name = 3"),
        (&*name, &*too_long),
    ] {
        let (found, broken) = problem(from, to);
        let line = line_of(&broken, to);
        assert_eq!(found, ImportProblem::WrongValue { line }, "{to}");
    }
}

// RG-613 : une clé absente est nommée. Sans aucune tolérance, à la différence de RG-609.
#[test]
fn a_missing_key_is_named() {
    for (line, key) in [
        ("schema = 1\n", "schema"),
        ("base = \"dark\"\n", "base"),
        ("text = \"#010203\"\n", "colors.text"),
    ] {
        let (found, _) = problem(line, "");
        assert_eq!(found, ImportProblem::Missing(key.to_owned()));
    }
    let source = theme().to_toml();
    let without = source.split("\n[accordion]").next().expect("the start");
    let missing = read(without).expect_err("incomplete");
    assert_eq!(missing, ImportProblem::Missing("accordion.fill".to_owned()));
}

// Avec plusieurs erreurs, celle du haut du fichier.
#[test]
fn the_first_mistake_of_the_file_is_reported() {
    let (_, broken) = problem("keyword = \"", "keyword = \"x");
    let broken = broken.replacen("accent = \"", "accent = \"x", 1);
    let line = line_of(&broken, "accent = ");
    assert_eq!(read(&broken), Err(ImportProblem::WrongColor { line }));
}

// RG-615 : la version passe avant tout le reste.
#[test]
fn another_version_is_refused_first() {
    for (found, expected) in [
        (0, ImportProblem::Obsolete { found: 0 }),
        (-1, ImportProblem::Obsolete { found: -1 }),
        (2, ImportProblem::TooRecent { found: 2 }),
    ] {
        let source = format!("schema = {found}\nunknown = 1\n[colors]\ntext = 3\n");
        assert_eq!(read(&source), Err(expected));
    }
}
