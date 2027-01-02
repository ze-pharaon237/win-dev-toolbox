//! Sauvegarder, restaurer et redémarrer, avec toute l'appli (F-101, F-102).

use std::{
    collections::BTreeMap,
    fs,
    path::PathBuf,
    sync::atomic::Ordering,
    time::{Duration, Instant},
};

use eframe::egui::Event as Input;
use egui_kittest::{Harness, kittest::Queryable};

use super::{
    app_closing_test::unsaved_tool,
    app_test::{click, open_section, open_with_tools},
    *,
};
use crate::{
    core::{settings::ThemeChoice, updates::updates_test::FakeUpdater},
    test_bench::TestFolder,
    tools,
    ui::pages::settings_page::data_section::data_windows::data_windows_test::with_target,
};

const CONFIRM: &str = "Remplacer toutes les données actuelles ?";

fn open(folder: &TestFolder, target: PathBuf) -> Harness<'static, App> {
    let app_folder = folder.app_folder();
    let tools = |logger: &Arc<Logger>| tools::all(logger, &app_folder);
    let mut harness = open_with_tools(folder.app_folder(), tools, 900.0, Arc::default());
    // Les emojis viennent d'une police de Windows, absente ici.
    let tofu = egui::MissingGlyphPolicy::Tofu;
    harness.ctx.set_missing_glyph_policy(tofu);
    let app = harness.state_mut();
    app.data = Some(with_target(&app.folder, &app.tools, target));
    harness
}

fn wait_for(harness: &mut Harness<'_, App>, text: &str) {
    let start = Instant::now();
    while harness.query_by_label(text).is_none() {
        assert!(start.elapsed() < Duration::from_secs(20), "{text}");
        std::thread::sleep(Duration::from_millis(5));
        harness.step();
    }
    harness.run_steps(2);
}

/// La fenêtre est affichée après la page et la barre de titre, qui ont parfois un bouton du même nom.
fn answer(harness: &mut Harness<'_, App>, button: &str) {
    let buttons = harness.get_all_by_label(button);
    buttons.last().expect("in the window").click();
    harness.run_steps(2);
}

/// Les réglages et `session/`, avec leur contenu.
fn data(folder: &TestFolder) -> BTreeMap<String, Vec<u8>> {
    let mut found = BTreeMap::new();
    let mut folders = vec![folder.path().join("session")];
    let mut files = vec![folder.path().join("settings.toml")];
    while let Some(next) = folders.pop() {
        for entry in fs::read_dir(next).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                folders.push(path);
            } else {
                files.push(path);
            }
        }
    }
    for path in files {
        let name = path.strip_prefix(folder.path()).expect("inside");
        let name = name.to_string_lossy().into_owned();
        found.insert(name, fs::read(&path).expect("a file"));
    }
    found
}

// RG-767, RG-774, RG-775 : tout est identique après un changement de PC.
#[test]
fn everything_moves_to_another_pc() {
    let (folder, other, out) = (TestFolder::new(), TestFolder::new(), TestFolder::new());
    let target = out.path().join("a.ngbbackup");
    let themes = folder.path().join("session/themes");
    fs::create_dir_all(&themes).expect("created");
    fs::write(themes.join("nuit.toml"), NativeTheme::Dark.source()).expect("fake theme");
    let mut harness = open(&folder, target.clone());
    open_section(&mut harness, "Apparence");
    click(&mut harness, "Clair");
    // Le bloc-notes est le dernier outil. Sa note n'est pas encore enregistrée.
    harness.state_mut().view = View::Tool(3);
    harness.run_steps(4);
    click(&mut harness, "Nouvelle note");
    harness.event(Input::Text("faux texte".to_owned()));
    harness.run_steps(2);
    open_section(&mut harness, "Données");
    click(&mut harness, "Sauvegarder…");
    wait_for(&mut harness, "Protéger avec un mot de passe");
    answer(&mut harness, "Protéger avec un mot de passe");
    answer(&mut harness, "Protéger avec un mot de passe");
    answer(&mut harness, "Sauvegarder…");
    wait_for(&mut harness, "Sauvegarde terminée");
    answer(&mut harness, "Fermer");
    let saved = data(&folder);
    assert!(saved.keys().any(|name| name.ends_with(".ngbmd")));
    let notes = saved.values().map(|bytes| String::from_utf8_lossy(bytes));
    assert!(notes.into_iter().any(|text| text.contains("faux texte")));

    let mut harness = open(&other, target);
    open_section(&mut harness, "Données");
    click(&mut harness, "Restaurer…");
    wait_for(&mut harness, CONFIRM);
    answer(&mut harness, "Restaurer");
    let start = Instant::now();
    while !harness.state().restarts.load(Ordering::Relaxed) {
        assert!(start.elapsed() < Duration::from_secs(20), "not restarted");
        harness.step();
    }
    assert!(harness.state().may_close);
    drop(harness);
    assert_eq!(restore::finish(other.path()), Ending::Restored);
    restore::clean(other.path());
    assert_eq!(data(&other), saved);
    let harness = open(&other, PathBuf::new());
    assert_eq!(harness.state().store.values.theme, Some(ThemeChoice::Light));
}

// RG-457, RG-775 : ce qui n'est pas enregistré est demandé d'abord. « Annuler » ne prépare rien.
#[test]
fn unsaved_changes_are_asked_before_restoring() {
    let (folder, out) = (TestFolder::new(), TestFolder::new());
    let target = out.path().join("a.ngbbackup");
    let mut harness = open_with_tools(
        folder.app_folder(),
        |_| vec![unsaved_tool("Fichier")],
        900.0,
        Arc::default(),
    );
    let app = harness.state_mut();
    app.data = Some(with_target(&app.folder, &app.tools, target));
    open_section(&mut harness, "Données");
    click(&mut harness, "Sauvegarder…");
    wait_for(&mut harness, "Protéger avec un mot de passe");
    answer(&mut harness, "Sauvegarder…");
    wait_for(&mut harness, "Sauvegarde terminée");
    answer(&mut harness, "Fermer");
    for (reply, restarts) in [("Annuler", false), ("Ne pas enregistrer", true)] {
        click(&mut harness, "Restaurer…");
        wait_for(&mut harness, CONFIRM);
        answer(&mut harness, "Restaurer");
        wait_for(&mut harness, "Enregistrer les changements ?");
        assert!(!folder.path().join(".restore/ready.json").exists());
        answer(&mut harness, reply);
        let start = Instant::now();
        while restarts && !harness.state().restarts.load(Ordering::Relaxed) {
            assert!(start.elapsed() < Duration::from_secs(20), "not restarted");
            harness.step();
        }
        harness.run_steps(2);
        assert_eq!(harness.state().restarts.load(Ordering::Relaxed), restarts);
        let is_ready = folder.path().join(".restore/ready.json").exists();
        assert_eq!(is_ready, restarts);
    }
}

// RG-775 : ce que l'ouverture suivante dit.
#[test]
fn the_next_opening_tells_how_it_ended() {
    for (restored, notice) in [
        (Ending::Restored, Notice::Restored),
        (Ending::PutBack, Notice::PreviousDataPutBack),
    ] {
        let folder = TestFolder::new();
        let app_folder = folder.app_folder();
        let (store, problem) = SettingsStore::load(&app_folder);
        let setup = Setup {
            logger: Arc::new(Logger::new(&app_folder, &store.values)),
            folder: app_folder,
            store,
            problem,
            system_language: Language::French,
            started: Arc::default(),
            update_program: FakeUpdater::answering([]),
            update_failed: false,
            restored,
            restarts: Arc::default(),
        };
        let app = App::new(&egui::Context::default(), Vec::new(), setup);
        assert_eq!(app.notices, [notice]);
    }
}

/// Le mot de passe, dans la mémoire du programme. Seul Linux la donne à lire dans un fichier.
#[cfg(target_os = "linux")]
mod password_in_memory {
    use eframe::egui::accesskit::Role;

    use super::*;
    use crate::core::i18n::KILOBYTE;

    const LENGTH: usize = 24;
    const PAGE: usize = 4096;

    /// Une lettre du faux mot de passe. Il n'est jamais écrit en entier, ni dans ce code, ni par le test.
    fn letter(index: usize) -> char {
        char::from(b'a' + ((index * 7 + 3) * (index + 5) % 26) as u8)
    }

    /// Combien de fois le mot de passe est dans la mémoire que le programme peut modifier.
    fn copies_in_memory() -> usize {
        use std::io::{Read as _, Seek as _, SeekFrom};

        let maps = fs::read_to_string("/proc/self/maps").expect("the memory map");
        let mut memory = fs::File::open("/proc/self/mem").expect("the memory");
        // Le morceau lu ne doit pas se trouver lui-même : il est relu tel quel s'il contient une copie.
        let mut block = vec![0; 1024 * KILOBYTE];
        let own = block.as_ptr() as usize..block.as_ptr() as usize + block.len();
        let first = letter(0) as u8;
        let mut count = 0;
        for line in maps.lines().filter(|line| line.contains(" rw")) {
            let (start, end) = line
                .split_once(' ')
                .expect("a range")
                .0
                .split_once('-')
                .expect("two ends");
            let address = |text| usize::from_str_radix(text, 16).expect("an address");
            let (mut at, end) = (address(start), address(end));
            while at < end {
                let size = block.len().min(end - at);
                let read = memory
                    .seek(SeekFrom::Start(at as u64))
                    .and_then(|_| memory.read(&mut block[..size]));
                // Un autre test vient de rendre cette page : les suivantes sont peut-être encore là.
                let Ok(size @ 1..) = read else {
                    at = (at / PAGE + 1) * PAGE;
                    continue;
                };
                let mut rest = &block[..size];
                while let Some(place) = rest.iter().position(|byte| *byte == first) {
                    rest = &rest[place..];
                    let is_own = own.contains(&(at + size - rest.len()));
                    let is_copy = rest.len() >= LENGTH
                        && (0..LENGTH).all(|index| rest[index] == letter(index) as u8);
                    count += usize::from(is_copy && !is_own);
                    rest = &rest[1..];
                }
                // Une copie à cheval sur deux morceaux est lue en entier la fois suivante.
                at += if size > LENGTH {
                    size - LENGTH + 1
                } else {
                    size
                };
            }
        }
        count
    }

    // RG-769 : une fois la sauvegarde finie, refusée ou annulée, le mot de passe n'est ni en mémoire ni sur le
    // disque.
    #[test]
    fn the_password_stays_nowhere() {
        let (folder, out) = (TestFolder::new(), TestFolder::new());
        let target = out.path().join("a.ngbbackup");
        let mut harness = open(&folder, target.clone());
        open_section(&mut harness, "Données");
        for end in ["Sauvegarder…", "Annuler"] {
            click(&mut harness, "Sauvegarder…");
            wait_for(&mut harness, "Protéger avec un mot de passe");
            answer(&mut harness, "Protéger avec un mot de passe");
            for field in ["Mot de passe de la sauvegarde", "Confirmer le mot de passe"] {
                harness
                    .get_by_role_and_label(Role::PasswordInput, field)
                    .click();
                harness.run_steps(2);
                for index in 0..LENGTH {
                    harness.event(Input::Text(letter(index).to_string()));
                    harness.step();
                }
            }
            // Les deux champs : la recherche sait donc trouver une copie.
            assert_eq!(copies_in_memory(), 2);
            answer(&mut harness, end);
            harness.run_steps(2);
            if end == "Sauvegarder…" {
                wait_for(&mut harness, "Sauvegarde terminée");
                answer(&mut harness, "Fermer");
            }
            assert_eq!(copies_in_memory(), 0, "{end}");
        }
        let password: String = (0..LENGTH).map(letter).collect();
        for bytes in data(&folder)
            .values()
            .chain([&fs::read(target).expect("a backup")])
        {
            assert!(!String::from_utf8_lossy(bytes).contains(&password));
        }
        let logs = fs::read_dir(folder.path().join("logs")).expect("the log");
        for log in logs.flatten() {
            let text = fs::read_to_string(log.path()).expect("a log");
            assert!(text.contains("data backed up") && !text.contains(&password));
        }
    }
}
