//! F-16 : les mises à jour, telles qu'on les voit à l'écran. `updater.exe` est remplacé.

use std::{fs, time::Duration};

use eframe::egui::{ViewportId, accesskit::Role};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use update_protocol::{CHECK, DOWNLOAD};

use super::{
    app_test::{click, click_switch, is_on, log, open_section, open_with},
    *,
};
use crate::{
    core::{
        settings::UpdateInterval,
        updates::updates_test::{DIGEST, FakeUpdater, version},
    },
    system::folder::SETTINGS_FILE,
    test_bench::TestFolder,
};

const NETWORK: Reply = Reply::Failed(Failure::Network);

const INSTALL_BUTTON: &str = "Télécharger et installer";

fn ready() -> Reply {
    Reply::Ready(version("9.9.9"), DIGEST)
}

fn available() -> Reply {
    Reply::Available(version("9.9.9"))
}

/// Attend la réponse du faux programme, puis redessine. Rend les ordres envoyés à la fenêtre.
fn wait_for_reply(harness: &mut Harness<'_, App>) -> Vec<ViewportCommand> {
    for _ in 0..500 {
        harness.step();
        let commands = &harness.output().viewport_output[&ViewportId::ROOT].commands;
        if !commands.is_empty() {
            return commands.clone();
        }
        if !matches!(
            harness.state().updates.state(),
            State::Checking | State::Downloading(_)
        ) {
            harness.run();
            return Vec::new();
        }
        thread::sleep(Duration::from_millis(5));
    }
    panic!("no answer");
}

/// Ouvre l'appli avec ces réglages, comme après la première image.
fn open_after(
    test: &TestFolder,
    settings: &str,
    program: &Arc<FakeUpdater>,
) -> Harness<'static, App> {
    fs::write(test.path().join(SETTINGS_FILE), settings).expect("fake settings");
    let mut harness = open_with(test.app_folder(), 0, 900.0, Arc::clone(program));
    let ctx = harness.ctx.clone();
    harness.state_mut().after_opening(&ctx);
    if !program.calls().is_empty() || harness.state().updates.state() == State::Checking {
        wait_for_reply(&mut harness);
    }
    harness
}

fn is_disabled(harness: &Harness<'_, App>, label: &str) -> bool {
    harness.get_by_label(label).accesskit_node().is_disabled()
}

// RG-748 : jamais de recherche automatique, sauf si je la demande.
#[test]
fn nothing_is_searched_by_default() {
    let test = TestFolder::new();
    let program = FakeUpdater::answering([available()]);
    let mut harness = open_after(&test, "", &program);
    assert!(program.calls().is_empty());
    open_section(&mut harness, "À propos");
    // RG-742
    assert!(!is_on(&harness, "Recherche automatique"));
    click_switch(&mut harness, "Recherche automatique");
    assert!(is_on(&harness, "Recherche automatique"));
    // Le choix vaut pour la prochaine recherche.
    assert!(program.calls().is_empty());
}

/// Comme si la dernière recherche datait de ce nombre d'heures, moins une minute ou plus une minute.
fn age(harness: &mut Harness<'_, App>, hours: u64, is_over: bool) {
    let hour = Duration::from_secs(3600 * hours);
    let minute = Duration::from_secs(60);
    let age = if is_over {
        hour + minute
    } else {
        hour - minute
    };
    let searched_at = Instant::now().checked_sub(age);
    harness.state_mut().searched_at = searched_at.expect("a past instant");
    harness.step();
}

// RG-748, RG-749 : une recherche à chaque démarrage, qui annonce la version sans rien télécharger.
#[test]
fn every_startup_searches_and_only_announces() {
    let test = TestFolder::new();
    let mut settings = "auto_update = true".to_owned();
    for _ in 0..2 {
        let program = FakeUpdater::answering([available()]);
        let harness = open_after(&test, &settings, &program);
        harness.get_by_label_contains("La version 9.9.9 est disponible");
        assert_eq!(program.calls(), [CHECK]);
        assert!(log(&test).contains("INFO  newer version found: 9.9.9"));
        drop(harness);
        settings = fs::read_to_string(test.path().join(SETTINGS_FILE)).expect("settings");
    }
}

// RG-748 : puis à la fréquence choisie, et seulement si la recherche automatique est active.
#[test]
fn a_long_session_searches_at_the_chosen_interval() {
    let choices = [
        ("hour", Some(1)),
        ("six_hours", Some(6)),
        ("day", Some(24)),
        ("only_at_startup", None),
    ];
    for (name, hours) in choices {
        let test = TestFolder::new();
        let program = FakeUpdater::answering([Reply::UpToDate; 3]);
        let settings = format!("auto_update = true\nupdate_interval = \"{name}\"");
        let mut harness = open_after(&test, &settings, &program);
        assert_eq!(program.calls(), [CHECK]);
        age(&mut harness, hours.unwrap_or(1000), false);
        assert_eq!(program.calls(), [CHECK], "{name}");
        age(&mut harness, hours.unwrap_or(1000), true);
        wait_for_reply(&mut harness);
        let count = program.calls().len();
        assert_eq!(count, if hours.is_some() { 2 } else { 1 }, "{name}");
        // L'attente repart de zéro.
        harness.step();
        assert_eq!(program.calls().len(), count);

        harness.state_mut().store.values.auto_update = false;
        age(&mut harness, 1000, true);
        assert_eq!(program.calls().len(), count, "{name}");
    }
}

// RG-751 : hors ligne, pas de message à chaque intervalle. Une version trouvée n'est plus cherchée, et son
// message masqué ne revient pas.
#[test]
fn an_interval_search_does_not_insist() {
    let test = TestFolder::new();
    let program = FakeUpdater::answering([Reply::UpToDate, NETWORK, available()]);
    let settings = "auto_update = true\nupdate_interval = \"hour\"";
    let mut harness = open_after(&test, settings, &program);
    age(&mut harness, 1, true);
    wait_for_reply(&mut harness);
    assert!(harness.state().notices.is_empty());
    assert!(log(&test).contains("WARN  update failed: network"));

    age(&mut harness, 1, true);
    wait_for_reply(&mut harness);
    let found = Notice::UpdateAvailable(version("9.9.9"));
    assert_eq!(harness.state().notices, [found]);
    click(&mut harness, "Masquer ce message");
    age(&mut harness, 1, true);
    harness.run();
    assert!(harness.state().notices.is_empty());
    assert_eq!(program.calls(), [CHECK; 3]);
}

// RG-749, RG-750 : téléchargée sans clic, annoncée une fois prête, puis installée sans second téléchargement.
#[test]
fn a_version_can_be_downloaded_before_the_click() {
    let test = TestFolder::new();
    let program = FakeUpdater::answering([available(), ready()]);
    let settings = "auto_update = true\non_update = \"download\"";
    let mut harness = open_after(&test, settings, &program);
    let is_ready = Notice::UpdateReady(version("9.9.9"));
    assert_eq!(harness.state().notices, [is_ready]);
    assert_eq!(program.calls(), [CHECK, DOWNLOAD]);
    assert!(log(&test).contains("INFO  version 9.9.9 downloaded"));

    open_section(&mut harness, "À propos");
    harness.get_by_label("La version 9.9.9 est téléchargée");
    harness.get_by_label("Installer").click();
    assert_eq!(wait_for_reply(&mut harness), [ViewportCommand::Close]);
    let install = format!("install {DIGEST}");
    assert_eq!(program.calls(), [CHECK, DOWNLOAD, &install]);
}

// RG-749 : sans recherche automatique, une recherche à la main ne télécharge rien.
#[test]
fn a_manual_search_only_downloads_when_it_is_automatic() {
    for is_automatic in [false, true] {
        let test = TestFolder::new();
        let program = FakeUpdater::answering([available(), ready()]);
        let mut harness = open_with(test.app_folder(), 0, 900.0, Arc::clone(&program));
        let values = &mut harness.state_mut().store.values;
        values.on_update = OnUpdate::Download;
        values.auto_update = is_automatic;
        open_section(&mut harness, "À propos");
        click(&mut harness, "Rechercher maintenant");
        wait_for_reply(&mut harness);
        assert!(harness.state().notices.is_empty());
        let expected = if is_automatic {
            "Installer"
        } else {
            INSTALL_BUTTON
        };
        assert!(!is_disabled(&harness, expected));
        assert_eq!(program.calls().len(), if is_automatic { 2 } else { 1 });
    }
}

// RG-748, RG-749 : les deux listes sont grisées sans recherche automatique, et « Par défaut » les remet.
#[test]
fn the_update_choices_follow_the_switch() {
    let test = TestFolder::new();
    let mut harness = open_with(test.app_folder(), 0, 900.0, FakeUpdater::answering([]));
    open_section(&mut harness, "À propos");
    let (interval, action) = ("Fréquence", "Quand une version est trouvée");
    let is_list_disabled = |harness: &Harness<'_, App>, name: &str| {
        let list = harness.get_by_role_and_label(Role::ComboBox, name);
        list.accesskit_node().is_disabled()
    };
    assert!(is_list_disabled(&harness, interval) && is_list_disabled(&harness, action));
    click_switch(&mut harness, "Recherche automatique");
    assert!(!is_list_disabled(&harness, interval) && !is_list_disabled(&harness, action));
    for (name, choice) in [
        (interval, "Toutes les heures"),
        (action, "Télécharger, puis prévenir"),
    ] {
        assert!(is_disabled(&harness, &format!("Par défaut : {name}")));
        harness.get_by_role_and_label(Role::ComboBox, name).click();
        harness.run();
        click(&mut harness, choice);
    }
    let values = &harness.state().store.values;
    assert_eq!(values.update_interval, UpdateInterval::Hour);
    assert_eq!(values.on_update, OnUpdate::Download);
    for name in [interval, action] {
        click(&mut harness, &format!("Par défaut : {name}"));
    }
    let values = &harness.state().store.values;
    assert_eq!(values.update_interval, UpdateInterval::default());
    assert_eq!(values.on_update, OnUpdate::default());
}

// RG-748 : rien ne pourrait être installé.
#[test]
fn no_automatic_search_in_a_read_only_folder() {
    let test = TestFolder::new();
    fs::write(test.path().join(SETTINGS_FILE), "auto_update = true").expect("fake settings");
    test.set_read_only(true);
    let program = FakeUpdater::answering([available(), available()]);
    let mut harness = open_with(test.app_folder(), 0, 900.0, Arc::clone(&program));
    let ctx = harness.ctx.clone();
    harness.state_mut().after_opening(&ctx);
    assert!(program.calls().is_empty());

    // RG-41 : chercher à la main reste possible, installer non.
    open_section(&mut harness, "À propos");
    click(&mut harness, "Rechercher maintenant");
    wait_for_reply(&mut harness);
    assert!(is_disabled(&harness, INSTALL_BUTTON));
}

// RG-54 : sans réseau, un message le dit, et l'appli continue.
#[test]
fn a_failed_search_is_announced() {
    let test = TestFolder::new();
    let program = FakeUpdater::answering([NETWORK, NETWORK, Reply::UpToDate]);
    let mut harness = open_after(&test, "auto_update = true", &program);
    harness.get_by_label_contains("GitHub est injoignable");
    assert!(log(&test).contains("WARN  update failed: network"));

    // À la main, le message du bandeau laisse la place au résultat dans les réglages.
    open_section(&mut harness, "À propos");
    click(&mut harness, "Rechercher maintenant");
    wait_for_reply(&mut harness);
    assert!(harness.state().notices.is_empty());
    harness.get_by_label_contains("GitHub est injoignable");
    click(&mut harness, "Rechercher maintenant");
    wait_for_reply(&mut harness);
    harness.get_by_label("Aucune version plus récente");
    // RG-752 : le jour et l'heure. L'heure est absente après une version plus ancienne de l'appli.
    let values = &mut harness.state_mut().store.values;
    let today = Local::now().date_naive().and_hms_opt(3, 21, 40);
    values.note_update_check(today.expect("a time"));
    harness.run();
    let day = Local::now().format("%d/%m/%Y");
    harness.get_by_label(&format!("Dernière recherche : {day} 03:21"));
    harness.state_mut().store.values.last_update_time = None;
    harness.run();
    harness.get_by_label(&format!("Dernière recherche : {day}"));
}

// RG-749, RG-52 : un clic cherche, un second installe. L'appli se ferme quand le fichier est prêt.
#[test]
fn installing_takes_a_second_click_then_closes_the_app() {
    let test = TestFolder::new();
    let program = FakeUpdater::answering([available(), ready()]);
    let mut harness = open_with(test.app_folder(), 0, 900.0, Arc::clone(&program));
    open_section(&mut harness, "À propos");
    click(&mut harness, "Rechercher maintenant");
    wait_for_reply(&mut harness);
    harness.get_by_label("La version 9.9.9 est disponible");
    assert!(harness.state().notices.is_empty());
    assert_eq!(program.calls(), [CHECK]);

    harness.get_by_label(INSTALL_BUTTON).click();
    let commands = wait_for_reply(&mut harness);
    assert_eq!(commands, [ViewportCommand::Close]);
    let install = format!("install {DIGEST}");
    assert_eq!(program.calls(), [CHECK, DOWNLOAD, &install]);
    assert!(log(&test).contains("INFO  installing version 9.9.9"));
}

// RG-51 : un fichier refusé n'est pas installé, et l'appli reste ouverte.
#[test]
fn a_refused_file_is_not_installed() {
    let test = TestFolder::new();
    let refused = Reply::Failed(Failure::Invalid);
    let program = FakeUpdater::answering([available(), refused]);
    let mut harness = open_with(test.app_folder(), 0, 900.0, Arc::clone(&program));
    open_section(&mut harness, "À propos");
    click(&mut harness, "Rechercher maintenant");
    wait_for_reply(&mut harness);
    harness.get_by_label(INSTALL_BUTTON).click();
    assert_eq!(wait_for_reply(&mut harness), []);
    harness.get_by_label_contains("Rien n'a été installé");
    assert_eq!(program.calls(), [CHECK, DOWNLOAD]);
}

// RG-52 : rouverte par updater.exe après un échec, l'ancienne version le dit.
#[test]
fn a_rolled_back_update_is_announced() {
    let test = TestFolder::new();
    let folder = test.app_folder();
    let (store, problem) = SettingsStore::load(&folder);
    let setup = Setup {
        logger: Arc::new(Logger::new(&folder, &store.values)),
        folder,
        store,
        problem,
        system_language: Language::French,
        started: Arc::default(),
        update_program: FakeUpdater::answering([]),
        update_failed: true,
        restored: Ending::Nothing,
        restarts: Arc::default(),
    };
    let app = App::new(&egui::Context::default(), Vec::new(), setup);
    assert_eq!(app.notices, [Notice::UpdateNotInstalled]);
    assert!(log(&test).contains("ERROR update not installed"));
}
