//! Tests de confidentialité (F-17, niveau 3) : un parcours complet, observé de l'extérieur par
//! `strace`. C'est `scripts/check-privacy.sh` qui juge les fichiers et le réseau (RG-12, RG-13).

use std::{env, fs, panic, path::Path, time::Duration};

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use eframe::egui::accesskit::Role;
use egui_kittest::{Harness, kittest::Queryable};

use super::{
    app_test::{click, click_tab, fake_tools, open, open_with_tools},
    *,
};
use crate::{
    core::logger,
    system::folder::{CACHE, SETTINGS_FILE},
    tools,
};

/// Tapé dans un outil, puis cherché partout sur le disque.
const MARKER: &str = "faux-texte-repere";

/// Le contenu de tous les fichiers du dossier, sous-dossiers compris.
fn all_contents(folder: &Path) -> String {
    let mut text = String::new();
    for entry in fs::read_dir(folder).expect("readable folder") {
        let path = entry.expect("readable entry").path();
        text += &if path.is_dir() {
            all_contents(&path)
        } else {
            fs::read_to_string(&path).expect("readable file")
        };
    }
    text
}

/// JWT : un token valide, un JSON incorrect, puis un secret. Le texte repère est dans les trois.
fn read_a_token(harness: &mut Harness<'_, App>) {
    let shows_marker = |harness: &Harness<'_, App>| {
        harness
            .get_all_by_role(Role::MultilineTextInput)
            .any(|field| field.value().is_some_and(|text| text.contains(MARKER)))
    };
    let encode = |text: &str| URL_SAFE_NO_PAD.encode(text);
    let header = encode(r#"{"alg":"HS256"}"#);
    let content = encode(&format!("{{\"sub\":\"{MARKER}\"}}"));
    click_tab(harness, "JWT");
    let mut fields = harness.get_all_by_role(Role::MultilineTextInput);
    fields.next().expect("token field").focus();
    drop(fields);
    harness.run();
    harness.event(egui::Event::Paste(format!("{header}.{content}.ZmF1eA")));
    // La lecture se fait dans son thread.
    for _ in 0..2000 {
        harness.run();
        if shows_marker(harness) {
            break;
        }
        thread::sleep(Duration::from_millis(1));
    }
    assert!(shows_marker(harness));
    harness.event(egui::Event::Paste(format!("{{{MARKER}")));
    harness.run();
    // Le secret, masqué, est le seul champ de ce type.
    harness.get_by_role(Role::PasswordInput).focus();
    harness.run();
    harness.event(egui::Event::Paste(MARKER.to_owned()));
    harness.run();
    let length = MARKER.chars().count();
    let secret = harness.get_by_role(Role::PasswordInput).value();
    assert_eq!(secret.map(|dots| dots.chars().count()), Some(length));
}

// RG-15, RG-28, RG-43, RG-44 : un texte saisi, suivi d'une erreur et d'un plantage, n'arrive jamais
// sur le disque. Lancé à part : le relevé des plantages vaut pour tout le programme de test.
#[test]
#[ignore = "started by scripts/check-privacy.sh, under strace"]
fn the_full_journey_keeps_the_text_private() {
    let root = env::var_os("JOURNEY_FOLDER").expect("folder given by the script");
    let root = Path::new(&root);
    let folder = || AppFolder::new(Some(root.to_owned()));

    // Premier lancement : tous les écrans, et un texte saisi dans un outil.
    let with_real_tools = |logger: &Arc<Logger>| {
        let mut tools = fake_tools(2);
        tools.extend(tools::all(logger));
        tools
    };
    let mut harness = open_with_tools(folder(), with_real_tools, 900.0, Arc::default());
    let log = Arc::clone(&harness.state().logger);
    logger::log_crashes(&log);
    log.write(Event::Started);
    click_tab(&mut harness, "Exemple");
    harness.get_by_role(Role::TextInput).focus();
    harness.run();
    harness.get_by_role(Role::TextInput).type_text(MARKER);
    harness.run();
    let typed = harness.get_by_role(Role::TextInput).value();
    assert_eq!(typed.as_deref(), Some(MARKER));
    read_a_token(&mut harness);
    click(&mut harness, "Accueil");
    click(&mut harness, "Réglages");

    // Une erreur : l'enregistrement est impossible, puis il remarche.
    let blocker = root.join(CACHE);
    fs::write(&blocker, "").expect("fake file written");
    click(&mut harness, "Débogage");
    fs::remove_file(&blocker).expect("fake file removed");
    // La recherche passe par un faux programme : le vrai est observé à part, sous Windows.
    for label in [
        "Au démarrage",
        "Chercher maintenant",
        "Clair",
        "7 jours",
        "Ouvrir le dossier",
    ] {
        click(&mut harness, label);
    }
    click(&mut harness, "English");

    // Un plantage dont le message cite le texte.
    let crash = panic::catch_unwind(|| panic!("cannot read {MARKER}"));
    assert!(crash.is_err());
    log.write(Event::Stopped);
    drop(harness);

    // Deuxième lancement : les réglages sont relus. Troisième : ils sont illisibles.
    let harness = open(folder(), 2, 900.0);
    harness.get_by_label("Settings");
    drop(harness);
    fs::write(root.join(SETTINGS_FILE), "not a setting").expect("fake settings");
    drop(open(folder(), 2, 900.0));

    let contents = all_contents(root);
    for expected in [
        "INFO  started",
        "ERROR settings not saved",
        "DEBUG settings saved",
        "ERROR crashed at",
        "INFO  stopped",
        "WARN  settings unreadable",
    ] {
        assert!(contents.contains(expected), "{expected}\n{contents}");
    }
    assert!(!contents.contains(MARKER), "{contents}");
}
