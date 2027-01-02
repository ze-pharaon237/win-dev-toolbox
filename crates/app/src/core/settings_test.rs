use super::*;
use crate::test_bench::TestFolder;

fn chosen() -> Settings {
    Settings {
        theme: Some(ThemeChoice::Light),
        theme_variant: None,
        custom_theme: None,
        language: Some(Language::French),
        log_enabled: false,
        log_level: LogLevel::Debug,
        log_days: NonZeroU16::new(30).expect("not zero"),
        auto_update: true,
        last_update_check: NaiveDate::from_ymd_opt(2026, 12, 28),
        last_update_time: NaiveTime::from_hms_opt(3, 21, 7),
        update_interval: UpdateInterval::SixHours,
        on_update: OnUpdate::Download,
        zoom: 130,
        window: Some(WindowPlace {
            x: -1200.0,
            y: 40.0,
            width: 1100.5,
            height: 720.0,
            maximized: true,
        }),
        tools: toml::Table::new(),
    }
}

fn write(test: &TestFolder, content: &str) {
    fs::write(test.path().join(SETTINGS_FILE), content).expect("fake settings written");
}

// RG-37 : sans fichier, les valeurs par défaut, et rien n'est écrit tant que rien n'a changé.
#[test]
fn missing_settings_give_the_defaults() {
    let test = TestFolder::new();
    let (store, problem) = SettingsStore::load(&test.app_folder());
    assert_eq!(store.values, Settings::default());
    assert_eq!(store.values.log_days.get(), 14);
    assert_eq!(problem, None);
    assert!(test.names().is_empty());
}

// RG-36 : les réglages enregistrés sont relus à l'ouverture suivante, et peuvent être remplacés.
#[test]
fn saved_settings_are_read_back() {
    let test = TestFolder::new();
    for values in [chosen(), Settings::default(), chosen()] {
        let (mut store, _) = SettingsStore::load(&test.app_folder());
        store.values = values.clone();
        store.save().expect("settings saved");
        let (store, problem) = SettingsStore::load(&test.app_folder());
        assert_eq!((store.values, problem), (values, None));
    }
    assert_eq!(test.names(), [CACHE, SETTINGS_FILE]);
}

// Le fichier est modifiable à la main : ces noms ne doivent plus changer.
#[test]
fn the_file_format_is_stable() {
    let text = "theme = \"light\"\nlanguage = \"fr\"\nlog_enabled = false\n\
                log_level = \"debug\"\nlog_days = 30\nauto_update = true\n\
                last_update_check = \"2026-12-28\"\nlast_update_time = \"03:21:07\"\n\
                update_interval = \"six_hours\"\non_update = \"download\"\nzoom = 130\n\n[window]\nx = -1200.0\ny = 40.0\n\
                width = 1100.5\nheight = 720.0\nmaximized = true\n";
    assert_eq!(toml::to_string(&chosen()).expect("valid settings"), text);
}

// ADR 0008 : un réglage absent ou inconnu ne rend pas le fichier illisible. Le Bloc-notes de
// Windows peut aussi ajouter une marque invisible au début.
#[test]
fn partial_unknown_or_bom_files_are_accepted() {
    for text in [
        "language = \"en\"",
        "language = \"en\"\nfuture = 1",
        "\u{feff}language = \"en\"",
    ] {
        let test = TestFolder::new();
        write(&test, text);
        let (store, problem) = SettingsStore::load(&test.app_folder());
        assert_eq!(store.values.language, Some(Language::English), "{text}");
        assert_eq!(store.values.log_days.get(), 14);
        assert_eq!(problem, None);
    }
}

// RG-37 : un fichier abîmé est mis de côté, jamais écrasé, même quand cela se répète.
#[test]
fn broken_settings_are_set_aside() {
    let test = TestFolder::new();
    let broken = ["not toml", "log_level = \"loud\"", "log_days = 0"];
    for text in broken {
        write(&test, text);
        let (store, problem) = SettingsStore::load(&test.app_folder());
        assert_eq!(store.values, Settings::default());
        assert_eq!(problem, Some(LoadProblem::SetAside));
        store.save().expect("settings saved");
    }
    let names = [
        "settings.invalid.toml",
        "settings.invalid-2.toml",
        "settings.invalid-3.toml",
    ];
    for (name, text) in names.into_iter().zip(broken) {
        let kept = fs::read_to_string(test.path().join(name)).expect("file set aside");
        assert_eq!(kept, text);
    }
}

// RG-37 : illisible et impossible à renommer, le fichier reste intact.
#[test]
fn settings_that_cannot_be_set_aside_are_never_overwritten() {
    let test = TestFolder::new();
    write(&test, "not toml");
    let folder = test.app_folder();
    // Le dossier devient non modifiable après l'essai d'écriture : le renommage échoue.
    test.set_read_only(true);
    let (store, problem) = SettingsStore::load(&folder);
    test.set_read_only(false);
    assert_eq!(problem, Some(LoadProblem::Stuck));
    assert!(store.save().is_err());
    let kept = fs::read_to_string(test.path().join(SETTINGS_FILE)).expect("file still there");
    assert_eq!(kept, "not toml");
}

// RG-41 : dossier non modifiable, les réglages sont lus mais rien n'est enregistré.
#[test]
fn a_read_only_folder_is_read_but_not_written() {
    let test = TestFolder::new();
    write(&test, "log_days = 7");
    test.set_read_only(true);
    let (mut store, problem) = SettingsStore::load(&test.app_folder());
    assert_eq!((store.values.log_days.get(), problem), (7, None));
    store.values = chosen();
    store.save().expect("nothing to do");
    assert_eq!(test.names(), [SETTINGS_FILE]);
}

// Disque plein ou fichier bloqué : l'échec est rendu, l'ancien fichier reste.
#[test]
fn a_failed_save_keeps_the_previous_file() {
    let test = TestFolder::new();
    write(&test, "log_days = 7");
    let (mut store, _) = SettingsStore::load(&test.app_folder());
    // Un fichier à la place du dossier `.cache/` : l'écriture échoue.
    fs::write(test.path().join(CACHE), "").expect("fake file written");
    store.values = chosen();
    assert!(store.save().is_err());
    let kept = fs::read_to_string(test.path().join(SETTINGS_FILE)).expect("file still there");
    assert_eq!(kept, "log_days = 7");
}

// ADR 0014 : la section d'un outil suit les autres réglages, et leur survit si elle est illisible.
#[test]
fn a_tool_section_is_kept_and_can_be_set_aside() {
    let test = TestFolder::new();
    write(&test, "log_days = 7\n[tools.jwt]\nhistory = false\n");
    let (mut store, problem) = SettingsStore::load(&test.app_folder());
    assert_eq!(problem, None);
    let section = store.values.tools["jwt"].as_table().expect("a section");
    assert_eq!(section["history"].as_bool(), Some(false));
    store.save().expect("settings saved");
    let (saved, _) = SettingsStore::load(&test.app_folder());
    assert_eq!(saved.values, store.values);

    assert_eq!(store.set_aside(), LoadProblem::SetAside);
    assert!(test.names().contains(&"settings.invalid.toml".to_owned()));
    assert_eq!(store.values.log_days.get(), 7);
    store.save().expect("settings saved");
}

// RG-594, RG-595 : « Sombre 2 » et un thème personnalisé sont retenus, avec leur base pour une version plus
// ancienne de l'appli.
#[test]
fn the_chosen_theme_is_read_back() {
    let test = TestFolder::new();
    let (mut store, _) = SettingsStore::load(&test.app_folder());
    assert_eq!(store.values.native_theme(), None);
    for theme in NativeTheme::ALL {
        store.values.choose_native_theme(theme);
        store.save().expect("settings saved");
        let (read, _) = SettingsStore::load(&test.app_folder());
        assert_eq!(read.values.native_theme(), Some(theme));
        assert_eq!(read.values.theme, Some(theme.base()));
    }
    let id = "vscode".to_owned();
    store.values.choose_custom_theme(id, ThemeChoice::Dark);
    store.save().expect("settings saved");
    let (mut read, _) = SettingsStore::load(&test.app_folder());
    assert_eq!(read.values.custom_theme.as_deref(), Some("vscode"));
    assert_eq!(read.values.native_theme(), Some(NativeTheme::Dark));
    read.values.follow_windows_theme();
    assert_eq!(read.values, Settings::default());
}

// RG-594 : le thème natif d'une version plus récente laisse voir sa base, sans perdre les autres réglages.
#[test]
fn an_unknown_native_theme_falls_back_to_its_base() {
    let test = TestFolder::new();
    write(
        &test,
        "theme = \"dark\"\ntheme_variant = \"dark-9\"\nlog_days = 7",
    );
    let (store, problem) = SettingsStore::load(&test.app_folder());
    assert_eq!(store.values.native_theme(), Some(NativeTheme::Dark));
    assert_eq!((store.values.log_days.get(), problem), (7, None));
}

// RG-489 : une place incorrecte est oubliée sans message, et les autres réglages restent.
#[test]
fn a_wrong_window_place_is_forgotten() {
    for section in [
        "window = 3",
        "[window]\nx = 10",
        "[window]\nx = \"left\"\ny = 0\nwidth = 1100\nheight = 720\nmaximized = false",
        "[window]\nx = nan\ny = 0\nwidth = 1100\nheight = 720\nmaximized = false",
        "[window]\nx = 0\ny = 0\nwidth = -5\nheight = 720\nmaximized = false",
        "[window]\nx = 0\ny = 0\nwidth = 1100\nheight = inf\nmaximized = false",
    ] {
        let test = TestFolder::new();
        write(&test, &format!("log_days = 7\n{section}"));
        let (store, problem) = SettingsStore::load(&test.app_folder());
        assert_eq!(store.values.log_days.get(), 7, "{section}");
        assert_eq!((store.values.window, problem), (None, None), "{section}");
    }
}

// RG-486 : le fichier se modifie à la main, avec des nombres entiers aussi.
#[test]
fn a_window_place_accepts_whole_numbers() {
    let test = TestFolder::new();
    let section = "[window]\nx = -10\ny = 0\nwidth = 1100\nheight = 720\nmaximized = false";
    write(&test, section);
    let (store, _) = SettingsStore::load(&test.app_folder());
    let place = store.values.window.expect("window place read");
    assert_eq!((place.x, place.width), (-10.0, 1100.0));
}

// RG-748, RG-752 : un fichier d'avant, sans l'heure ni les nouveaux choix, se lit encore.
#[test]
fn a_file_without_the_new_update_settings_is_read() {
    let test = TestFolder::new();
    write(
        &test,
        "auto_update = true\nlast_update_check = \"2026-12-28\"",
    );
    let (store, problem) = SettingsStore::load(&test.app_folder());
    let values = store.values;
    assert_eq!(problem, None);
    assert!(values.auto_update && values.last_update_check.is_some());
    assert_eq!(values.last_update_time, None);
    assert_eq!(values.update_interval, UpdateInterval::Day);
    assert_eq!(values.on_update, OnUpdate::Tell);
}

// RG-753, RG-754 : tout revient au départ, sauf ce qui n'est pas un choix. Une durée n'est jamais raccourcie.
#[test]
fn a_reset_gives_the_defaults_without_shortening_the_log() {
    for (days, expected) in [(7, 14), (14, 14), (30, 30)] {
        let before = Settings {
            log_days: NonZeroU16::new(days).expect("not zero"),
            tools: toml::from_str("[jwt]\nhistory = false").expect("a section"),
            ..chosen()
        };
        let mut values = before.clone();
        values.reset();
        let kept = Settings {
            log_days: NonZeroU16::new(expected).expect("not zero"),
            last_update_check: before.last_update_check,
            last_update_time: before.last_update_time,
            window: before.window,
            tools: before.tools,
            ..Settings::default()
        };
        assert_eq!(values, kept);
    }
}
