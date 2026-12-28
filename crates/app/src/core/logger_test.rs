use std::{num::NonZeroU16, sync::Mutex};

use super::*;
use crate::system::folder::folder_test::TestFolder;

fn settings(days: u16, level: LogLevel) -> Settings {
    Settings {
        log_level: level,
        log_days: NonZeroU16::new(days).expect("not zero"),
        ..Settings::default()
    }
}

fn at(text: &str) -> NaiveDateTime {
    NaiveDateTime::parse_from_str(text, "%Y-%m-%d %H:%M:%S").expect("valid date")
}

/// Un journal dont le test règle l'heure.
fn logger_at(test: &TestFolder, start: &str) -> (Logger, Arc<Mutex<NaiveDateTime>>) {
    let time = Arc::new(Mutex::new(at(start)));
    let shown = Arc::clone(&time);
    let clock = Box::new(move || *shown.lock().expect("clock"));
    let logger = Logger::with_clock(&test.app_folder(), &Settings::default(), clock);
    (logger, time)
}

fn read(test: &TestFolder, name: &str) -> String {
    fs::read_to_string(test.path().join(LOGS).join(name)).expect("log file")
}

fn add_file(test: &TestFolder, name: &str) {
    append(&test.path().join(LOGS), name, "fake\n").expect("fake log written");
}

fn log_names(test: &TestFolder) -> Vec<String> {
    let entries = fs::read_dir(test.path().join(LOGS)).expect("logs folder");
    let mut names: Vec<String> = entries
        .map(|entry| entry.expect("readable entry").file_name())
        .map(|name| name.to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

// RG-43, RG-61 : une ligne par événement, en anglais, à la suite des précédentes.
#[test]
fn events_are_written_one_per_line() {
    let test = TestFolder::new();
    let (logger, _) = logger_at(&test, "2026-12-27 09:05:07");
    logger.write(Event::Started);
    logger.write(Event::SettingsNotSaved(io::ErrorKind::StorageFull));
    logger.write(Event::Stopped);
    let version = env!("CARGO_PKG_VERSION");
    let expected = format!(
        "09:05:07 INFO  started version={version}\n\
         09:05:07 ERROR settings not saved: StorageFull\n\
         09:05:07 INFO  stopped\n"
    );
    assert_eq!(read(&test, "2026-12-27.log"), expected);
}

// RG-11, RG-43 : un traitement note l'outil, sa durée et sa fin. Un échec est une erreur.
#[test]
fn a_task_is_written_with_its_end_and_duration() {
    let test = TestFolder::new();
    let (logger, _) = logger_at(&test, "2026-12-27 09:05:07");
    for end in [TaskEnd::Done, TaskEnd::Cancelled, TaskEnd::Failed] {
        logger.write(Event::Task {
            tool: "jwt",
            end,
            elapsed: Duration::from_millis(1234),
        });
    }
    assert_eq!(
        read(&test, "2026-12-27.log"),
        "09:05:07 INFO  task done tool=jwt ms=1234\n\
         09:05:07 INFO  task cancelled tool=jwt ms=1234\n\
         09:05:07 ERROR task failed tool=jwt ms=1234\n"
    );
}

// RG-42 : à minuit, un nouveau fichier, et l'ancien devenu trop vieux est supprimé.
#[test]
fn the_file_changes_at_midnight() {
    let test = TestFolder::new();
    let (logger, time) = logger_at(&test, "2026-12-31 23:59:59");
    add_file(&test, "2026-12-17.log");
    logger.write(Event::Started);
    assert_eq!(log_names(&test), ["2026-12-17.log", "2026-12-31.log"]);

    *time.lock().expect("clock") = at("2027-01-01 00:00:00");
    logger.write(Event::Stopped);
    assert_eq!(log_names(&test), ["2026-12-31.log", "2027-01-01.log"]);
    assert!(read(&test, "2026-12-31.log").contains("started"));
    assert_eq!(read(&test, "2027-01-01.log"), "00:00:00 INFO  stopped\n");
}

// RG-42 : plus de 14 jours, ou la durée choisie. Rien d'autre qu'un journal n'est supprimé.
#[test]
fn old_files_are_deleted_and_only_logs() {
    let test = TestFolder::new();
    let (logger, _) = logger_at(&test, "2026-12-27 12:00:00");
    let others = [
        "2020-1-5.log",
        "2020-01-05.log.txt",
        "2020-01-05.txt",
        "notes.log",
    ];
    for name in others {
        add_file(&test, name);
    }
    for name in [
        "2026-12-12.log",
        "2026-12-13.log",
        "2026-12-20.log",
        "2026-12-27.log",
    ] {
        add_file(&test, name);
    }
    let kept = |logs: &[&str]| {
        let mut names: Vec<String> = others.iter().chain(logs).map(|&name| name.into()).collect();
        names.sort();
        names
    };
    logger.clean();
    let expected = kept(&["2026-12-13.log", "2026-12-20.log", "2026-12-27.log"]);
    assert_eq!(log_names(&test), expected);

    logger.configure(&settings(6, LogLevel::Info));
    logger.clean();
    assert_eq!(log_names(&test), kept(&["2026-12-27.log"]));
}

// RG-41 : dossier non modifiable, rien n'est noté et rien n'échoue.
#[test]
fn nothing_is_logged_in_a_read_only_folder() {
    let test = TestFolder::new();
    test.set_read_only(true);
    let (logger, _) = logger_at(&test, "2026-12-27 12:00:00");
    logger.write(Event::Started);
    logger.clean();
    assert!(test.names().is_empty());
}

// RG-15, RG-44 : un plantage note l'endroit du code, jamais le message, qui peut citer un texte.
#[test]
fn a_crash_logs_the_place_without_the_message() {
    let test = TestFolder::new();
    let (logger, _) = logger_at(&test, "2026-12-27 12:00:00");
    log_crashes(&Arc::new(logger));
    let marker = "faux-texte-repere";
    let crash = panic::catch_unwind(|| panic!("cannot read {marker}"));
    let _ = panic::take_hook();
    assert!(crash.is_err());
    let log = read(&test, "2026-12-27.log");
    assert!(log.contains("ERROR crashed at "), "{log}");
    assert!(log.contains("logger_test.rs:"), "{log}");
    assert!(!log.contains(marker), "{log}");
}

// RG-66 : chaque niveau comprend les plus graves, et rien de plus détaillé.
#[test]
fn each_level_includes_the_more_serious_ones() {
    let all = ["ERROR", "WARN", "INFO", "DEBUG"];
    let levels = [
        LogLevel::Error,
        LogLevel::Warning,
        LogLevel::Info,
        LogLevel::Debug,
    ];
    for (index, level) in levels.into_iter().enumerate() {
        let test = TestFolder::new();
        let (logger, _) = logger_at(&test, "2026-12-27 12:00:00");
        logger.configure(&settings(14, level));
        logger.write(Event::SettingsStuck);
        logger.write(Event::SettingsSetAside);
        logger.write(Event::Started);
        logger.write(Event::SettingsSaved);
        let log = read(&test, "2026-12-27.log");
        let written: Vec<&str> = log
            .lines()
            .filter_map(|line| line.split_whitespace().nth(1))
            .collect();
        assert_eq!(written, all[..=index], "{level:?}");
    }
}

// RG-65 : désactivé, rien n'est écrit, même une erreur. RG-42 : les anciens fichiers restent,
// puis sont supprimés après la durée choisie. Réactivé, le journal reprend.
#[test]
fn a_disabled_log_writes_nothing_but_still_cleans() {
    let test = TestFolder::new();
    let (logger, time) = logger_at(&test, "2026-12-27 12:00:00");
    let disabled = Settings {
        log_enabled: false,
        ..settings(14, LogLevel::Debug)
    };
    logger.configure(&disabled);
    logger.write(Event::SettingsStuck);
    assert!(test.names().is_empty());

    add_file(&test, "2026-12-13.log");
    add_file(&test, "2026-12-20.log");
    logger.clean();
    assert_eq!(log_names(&test), ["2026-12-13.log", "2026-12-20.log"]);
    *time.lock().expect("clock") = at("2026-12-28 00:00:00");
    logger.write(Event::Stopped);
    assert_eq!(log_names(&test), ["2026-12-20.log"]);

    logger.configure(&Settings::default());
    logger.write(Event::Stopped);
    assert_eq!(log_names(&test), ["2026-12-20.log", "2026-12-28.log"]);
}

// RG-66 : au niveau Débogage, le nettoyage est noté.
#[test]
fn debug_level_reports_the_cleaning() {
    let test = TestFolder::new();
    let (logger, _) = logger_at(&test, "2026-12-27 12:00:00");
    logger.configure(&settings(14, LogLevel::Debug));
    add_file(&test, "2026-01-01.log");
    logger.clean();
    let log = read(&test, "2026-12-27.log");
    assert_eq!(log, "12:00:00 DEBUG old logs deleted: 1\n");
}
