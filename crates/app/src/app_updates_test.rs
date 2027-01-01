//! F-16 : les mises à jour, telles qu'on les voit à l'écran. `updater.exe` est remplacé.

use std::{fs, time::Duration};

use chrono::Days;
use eframe::egui::ViewportId;
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use update_protocol::{CHECK, DOWNLOAD};

use super::{
    app_test::{click, is_selected, log, open_section, open_with},
    *,
};
use crate::{
    core::updates::{
        State,
        updates_test::{DIGEST, FakeUpdater, version},
    },
    system::folder::SETTINGS_FILE,
    test_bench::TestFolder,
};

const NETWORK: Reply = Reply::Failed(Failure::Network);

fn available() -> Reply {
    Reply::Available(version("9.9.9"))
}

/// Attend la réponse du faux programme, puis redessine. Rend les ordres envoyés à la fenêtre.
fn wait_for_reply(harness: &mut Harness<'_, App>) -> Vec<ViewportCommand> {
    for _ in 0..500 {
        harness.step();
        if !matches!(
            harness.state().updates.state(),
            State::Checking | State::Downloading(_)
        ) {
            harness.run();
            return Vec::new();
        }
        let commands = &harness.output().viewport_output[&ViewportId::ROOT].commands;
        if !commands.is_empty() {
            return commands.clone();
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

// RG-49 : jamais de recherche automatique, sauf si je la demande.
#[test]
fn nothing_is_searched_by_default() {
    let test = TestFolder::new();
    let program = FakeUpdater::answering([available()]);
    let mut harness = open_after(&test, "", &program);
    assert!(program.calls().is_empty());
    open_section(&mut harness, "Mises à jour");
    assert!(is_selected(&harness, "Jamais"));
    click(&mut harness, "Au démarrage");
    // Le choix vaut pour les prochains démarrages.
    assert!(program.calls().is_empty());
}

// RG-49, RG-50 : une recherche par jour au plus, qui annonce la version sans rien télécharger.
#[test]
fn the_automatic_search_runs_once_a_day_and_only_announces() {
    let today = Local::now().date_naive();
    let yesterday = today - Days::new(1);
    let test = TestFolder::new();
    let program = FakeUpdater::answering([available()]);
    let settings = format!("auto_update = true\nlast_update_check = \"{yesterday}\"");
    let harness = open_after(&test, &settings, &program);
    harness.get_by_label_contains("La version 9.9.9 est disponible");
    assert_eq!(program.calls(), [CHECK]);
    assert!(log(&test).contains("INFO  newer version found: 9.9.9"));
    drop(harness);

    // Même jour : le réglage enregistré suffit à empêcher une seconde recherche.
    let saved = fs::read_to_string(test.path().join(SETTINGS_FILE)).expect("settings");
    assert!(saved.contains(&today.to_string()), "{saved}");
    let program = FakeUpdater::answering([available()]);
    let harness = open_after(&test, &saved, &program);
    assert!(program.calls().is_empty());
    assert!(harness.state().notices.is_empty());
}

// RG-49 : si le jour ne peut pas être noté, la recherche recommencerait à chaque démarrage.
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
    open_section(&mut harness, "Mises à jour");
    click(&mut harness, "Rechercher maintenant");
    wait_for_reply(&mut harness);
    assert!(is_disabled(&harness, "Installer"));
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
    open_section(&mut harness, "Mises à jour");
    click(&mut harness, "Rechercher maintenant");
    wait_for_reply(&mut harness);
    assert!(harness.state().notices.is_empty());
    harness.get_by_label_contains("GitHub est injoignable");
    click(&mut harness, "Rechercher maintenant");
    wait_for_reply(&mut harness);
    harness.get_by_label("Aucune version plus récente");
}

// RG-50, RG-52 : un clic cherche, un second installe. L'appli se ferme quand le fichier est prêt.
#[test]
fn installing_takes_a_second_click_then_closes_the_app() {
    let test = TestFolder::new();
    let ready = Reply::Ready(version("9.9.9"), DIGEST);
    let program = FakeUpdater::answering([available(), ready]);
    let mut harness = open_with(test.app_folder(), 0, 900.0, Arc::clone(&program));
    open_section(&mut harness, "Mises à jour");
    click(&mut harness, "Rechercher maintenant");
    wait_for_reply(&mut harness);
    harness.get_by_label("La version 9.9.9 est disponible");
    assert!(harness.state().notices.is_empty());
    assert_eq!(program.calls(), [CHECK]);

    harness.get_by_label("Installer").click();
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
    open_section(&mut harness, "Mises à jour");
    click(&mut harness, "Rechercher maintenant");
    wait_for_reply(&mut harness);
    harness.get_by_label("Installer").click();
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
    };
    let app = App::new(&egui::Context::default(), Vec::new(), setup);
    assert_eq!(app.notices, [Notice::UpdateNotInstalled]);
    assert!(log(&test).contains("ERROR update not installed"));
}
