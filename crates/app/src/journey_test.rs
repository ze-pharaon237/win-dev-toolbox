//! Tests de confidentialité (F-17, niveau 3) : un parcours complet, observé de l'extérieur par
//! `strace`. C'est `scripts/check-privacy.sh` qui juge les fichiers et le réseau (RG-12, RG-13).

use std::{
    env, fs, panic,
    path::{Path, PathBuf},
    time::Duration,
};

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use eframe::egui::accesskit::Role;
use egui_kittest::{
    Harness, Node,
    kittest::{NodeT, Queryable},
};
use egui_phosphor::regular as icons;

use super::{
    app_test::{click, click_tab, fake_tools, open, open_with_tools},
    *,
};
use crate::{
    core::logger,
    system::folder::{CACHE, SESSION, SETTINGS_FILE},
    tools::{
        self,
        ansible_vault::value_for_tests as value,
        trivy::fake_trivy_test::{self as fake_trivy, VULNERABLE},
    },
};

/// Tapé dans un outil, puis cherché partout sur le disque.
const MARKER: &str = "faux-texte-repere";
/// RG-123 : une clé, avec le réglage « Non ». Elle n'est jamais écrite, même pendant le travail.
const SECRET: &str = "fausse-cle-repere";

/// RG-196 : un vault de test, son mot de passe et son contenu. Rien n'en est écrit, même pendant le
/// travail.
const VAULT: &str = include_str!("tools/ansible_vault/test_vaults/file-1.1.txt");
const VAULT_PASSWORD: &str = "faux-mot-de-passe";
const VAULT_CONTENT: &str = "valeur-fausse";
/// Le début de sa deuxième ligne.
const VAULT_DIGITS: &str = "61313261336438616530343864363664";
/// Ajouté au texte clair, au nom et à l'étiquette.
const VAULT_TYPED: &str = "faux-ajout-repere";

/// Répété, il dépasse 1 Mo une fois chiffré : la page passe par le cache (RG-210).
const VAULT_BIG_LINE: &str = "faux-gros-contenu\n";

/// RG-43 : le dossier d'un faux projet. Il n'arrive ni dans le journal, ni dans les réglages, ni dans ce
/// que reçoit Trivy. Seule la liste des scans le garde.
const PROJECT: &str = "faux-projet-repere";

/// RG-43 : écrit dans la note. Elle est gardée en clair (RG-354), et son texte n'arrive nulle part
/// ailleurs.
const NOTE: &str = "faux-memo-repere";

/// Le contenu de tous les fichiers du dossier, sous-dossiers compris.
fn all_contents(folder: &Path) -> String {
    let mut text = String::new();
    for entry in fs::read_dir(folder).expect("readable folder") {
        let path = entry.expect("readable entry").path();
        text += &if path.is_dir() {
            all_contents(&path)
        } else {
            String::from_utf8_lossy(&fs::read(&path).expect("readable file")).into_owned()
        };
    }
    text
}

/// JWT : un token valide, un JSON incorrect, puis un secret.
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
    harness.run_steps(8);
    harness.event(egui::Event::Paste(format!("{header}.{content}.ZmF1eA")));
    // La lecture se fait dans son thread.
    for _ in 0..2000 {
        harness.run_steps(8);
        if shows_marker(harness) {
            break;
        }
        thread::sleep(Duration::from_millis(1));
    }
    assert!(shows_marker(harness));
    harness.event(egui::Event::Paste(format!("{{{MARKER}")));
    harness.run_steps(8);
    // Le secret, masqué, est le seul champ de ce type.
    harness.get_by_role(Role::PasswordInput).focus();
    harness.run_steps(8);
    harness.event(egui::Event::Paste(SECRET.to_owned()));
    harness.run_steps(8);
    let length = SECRET.chars().count();
    let secret = harness.get_by_role(Role::PasswordInput).value();
    assert_eq!(secret.map(|dots| dots.chars().count()), Some(length));
}

/// Attend la fin d'un calcul, fait dans son thread.
fn wait_for_state(harness: &mut Harness<'_, App>, state: &str) {
    for _ in 0..2000 {
        harness.run_steps(8);
        if harness.query_by_label(state).is_some() {
            return;
        }
        thread::sleep(Duration::from_millis(1));
    }
    panic!("never {state}");
}

/// Ansible Vault : un vault ouvert, puis modifié et chiffré avec un autre mot de passe.
fn read_a_vault(harness: &mut Harness<'_, App>) {
    click_tab(harness, "Ansible Vault");
    harness.get_by_role(Role::PasswordInput).focus();
    harness.run_steps(8);
    harness.event(egui::Event::Paste(VAULT_PASSWORD.to_owned()));
    harness.run_steps(8);
    // « Chiffré » est le premier champ de ce type, « Clair » le second.
    let fields = |harness: &Harness<'_, App>, place: usize| {
        let mut fields = harness.get_all_by_role(Role::MultilineTextInput);
        fields.nth(place).expect("a field").focus();
    };
    fields(harness, 0);
    harness.run_steps(8);
    harness.event(egui::Event::Paste(VAULT.to_owned()));
    let state = |icon: &str, text: &str| format!("{icon} {text}");
    wait_for_state(harness, &state(icons::LOCK_OPEN, "Déchiffré"));
    fields(harness, 1);
    harness.run_steps(8);
    harness.event(egui::Event::Paste(VAULT_TYPED.to_owned()));
    wait_for_state(harness, &state(icons::LOCK, "Chiffré"));
    click(harness, "Valeur YAML");
    for name in ["Nom", "Vault ID"] {
        let is_field = |node: &Node<'_>| node.accesskit_node().role() == Role::TextInput;
        let mut nodes = harness.get_all_by_label(name);
        nodes.find(is_field).expect("a field").focus();
        drop(nodes);
        harness.run_steps(8);
        harness.event(egui::Event::Paste(VAULT_TYPED.to_owned()));
        harness.run_steps(8);
    }
    harness.get_by_role(Role::PasswordInput).focus();
    harness.run_steps(8);
    harness.event(egui::Event::Paste("x".to_owned()));
    wait_for_state(harness, &state(icons::KEY, "Nouveau mot de passe"));
}

/// Ansible Vault : toutes les valeurs d'un YAML, dont une grosse, puis un passage par le cache.
fn read_a_big_yaml(harness: &mut Harness<'_, App>, root: &Path) {
    let big = value(
        "gros: ",
        "dev",
        &VAULT_BIG_LINE.repeat(20_000),
        VAULT_PASSWORD,
    );
    let small = value("mot: ", "dev", VAULT_CONTENT, VAULT_PASSWORD);
    click(harness, "Effacer");
    harness.get_by_role(Role::PasswordInput).focus();
    harness.run_steps(8);
    harness.event(egui::Event::Paste(VAULT_PASSWORD.to_owned()));
    harness.run_steps(8);
    let mut fields = harness.get_all_by_role(Role::MultilineTextInput);
    fields.next().expect("a field").focus();
    drop(fields);
    harness.run_steps(8);
    harness.event(egui::Event::Paste(small + &big));
    let opened = format!("{} 2 valeurs déchiffrées sur 2", icons::LOCK_OPEN);
    wait_for_state(harness, &opened);
    click(harness, "Accueil");
    let cache = root.join(CACHE).join("ansible-vault").join("page.cache");
    for _ in 0..2000 {
        if cache.exists() {
            break;
        }
        thread::sleep(Duration::from_millis(1));
    }
    assert!(cache.exists());
    let contents = all_contents(root);
    for text in [
        VAULT_PASSWORD,
        VAULT_CONTENT,
        VAULT_BIG_LINE.trim_end(),
        "$ANSIBLE_VAULT",
    ] {
        assert!(!contents.contains(text));
    }
    click_tab(harness, "Ansible Vault");
    wait_for_state(harness, &opened);
    assert!(!cache.exists());
}

/// Un fichier choisi par la souris, pour l'outil Trivy.
#[derive(Debug)]
struct Dropped(PathBuf);

impl egui::DroppedFile for Dropped {
    fn path(&self) -> &Path {
        &self.0
    }
    fn bytes(&self) -> Result<Vec<u8>, String> {
        Err("never read".to_owned())
    }
}

/// Trivy : un premier téléchargement accepté, puis un scan. RG-258 : rien hors du dossier de l'appli.
/// C'est un faux Trivy : le vrai a été observé à part, dans Docker.
fn scan_a_file(harness: &mut Harness<'_, App>, root: &Path) {
    fake_trivy::prepare(root);
    fake_trivy::copy_script(&root.join("trivy.exe"));
    fs::write(root.join("fake/scan.json"), VULNERABLE).expect("answer written");
    let project = root.join(PROJECT);
    fs::create_dir_all(&project).expect("folder created");
    let file = project.join("package-lock.json");
    fs::write(&file, "{}").expect("file written");

    click_tab(harness, "Trivy");
    harness.input_mut().dropped_files = vec![Arc::new(Dropped(file))];
    // RG-302 : le fichier est d'abord proposé, une fois regardé par un autre thread.
    wait_for_state(harness, "Scanner 1 fichier");
    harness.get_by_label("Scanner 1 fichier").click();
    harness.run_steps(8);
    // Pas « click » : il attend une fenêtre immobile, ce qu'elle n'est pas pendant un scan.
    harness.get_by_label("Télécharger").click();
    // RG-303 : la ligne du fichier, puis son résultat.
    wait_for_state(harness, "8/8");
    let parent = root.file_name().expect("a name").to_string_lossy();
    let line = format!("{parent}.{PROJECT}:latest package-lock.json");
    harness.get_by_label(&line).click();
    wait_for_state(
        harness,
        &format!("{} 8 vulnérabilités", icons::SHIELD_WARNING),
    );
    let left = [".cache/trivy/tmp", ".cache/trivy/scan", ".cache/trivy/home"];
    assert!(left.iter().all(|folder| !root.join(folder).exists()));
}

/// Bloc-notes : une note écrite, enregistrée en quittant l'outil.
fn write_a_note(harness: &mut Harness<'_, App>, root: &Path) {
    click_tab(harness, "Bloc-notes");
    // La lecture du dossier se fait dans un thread.
    wait_for_state(harness, "Nouvelle");
    click(harness, "Nouvelle");
    wait_for_state(harness, "0 caractère");
    harness.event(egui::Event::Text(NOTE.to_owned()));
    harness.run_steps(8);
    click(harness, "Accueil");
    let file = root.join(SESSION).join("notes").join("1.note");
    for _ in 0..2000 {
        if file.exists() {
            break;
        }
        thread::sleep(Duration::from_millis(1));
    }
    let content = fs::read_to_string(file).expect("a saved note");
    assert!(content.contains(NOTE));
}

// RG-15, RG-28, RG-43, RG-44 : un texte saisi, suivi d'une erreur et d'un plantage, n'arrive jamais
// dans le journal ni dans les réglages. RG-134 : non gardé, il disparaît à la fermeture. Lancé à
// part : le relevé des plantages vaut pour tout le programme de test.
#[test]
#[ignore = "started by scripts/check-privacy.sh, under strace"]
fn the_full_journey_keeps_the_text_private() {
    let root = env::var_os("JOURNEY_FOLDER").expect("folder given by the script");
    let root = Path::new(&root);
    let folder = || AppFolder::new(Some(root.to_owned()));

    // Premier lancement : tous les écrans, et un texte saisi dans un outil.
    let with_real_tools = |logger: &Arc<Logger>| {
        let mut tools = fake_tools(2);
        tools.extend(tools::all(logger, &folder()));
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
    click(&mut harness, "Réglages");
    // RG-123 : les secrets du JWT, premier outil de la page. Ansible Vault garde son réglage : son mot
    // de passe ne doit pas être écrit pour autant avant la fermeture (RG-236).
    let first_no = |harness: &Harness<'_, App>, act: fn(&Node<'_>)| {
        let mut nodes = harness.get_all_by_label("Non");
        act(&nodes.next().expect("the JWT setting"));
    };
    first_no(&harness, |node| node.scroll_to_me());
    harness.run();
    first_no(&harness, |node| node.click());
    harness.run();
    read_a_token(&mut harness);
    read_a_vault(&mut harness);
    read_a_big_yaml(&mut harness, root);
    scan_a_file(&mut harness, root);
    write_a_note(&mut harness, root);
    click(&mut harness, "Accueil");
    click(&mut harness, "Réglages");

    // Une erreur : l'enregistrement est impossible, puis il remarche.
    let blocker = root.join(CACHE).join(SETTINGS_FILE);
    fs::create_dir(&blocker).expect("fake folder created");
    click(&mut harness, "Débogage");
    fs::remove_dir(&blocker).expect("fake folder removed");
    // La recherche passe par un faux programme : le vrai est observé à part, sous Windows.
    for label in ["Au démarrage", "Chercher maintenant", "Clair"] {
        click(&mut harness, label);
    }
    // Le bloc-notes a les mêmes boutons, plus bas : les premiers sont ceux du journal.
    for label in ["7 jours", "Ouvrir le dossier"] {
        let first = |harness: &Harness<'_, App>, act: fn(&Node<'_>)| {
            let mut nodes = harness.get_all_by_label(label);
            act(&nodes.next().expect("the log setting"));
        };
        first(&harness, |node| node.scroll_to_me());
        harness.run();
        first(&harness, |node| node.click());
        harness.run();
    }
    click(&mut harness, "English");

    // Un plantage dont le message cite le texte.
    let crash = panic::catch_unwind(|| panic!("cannot read {MARKER}"));
    assert!(crash.is_err());
    // ADR 0014 : pendant le travail, la page est dans `.cache/`, sans sa clé.
    let contents = all_contents(root);
    assert!(contents.contains(MARKER) && !contents.contains(SECRET));
    // La page Ansible Vault, elle, y est chiffrée (RG-211).
    assert!(root.join(CACHE).join("ansible-vault").exists());
    for text in [VAULT_PASSWORD, VAULT_CONTENT, VAULT_DIGITS, VAULT_TYPED] {
        assert!(!contents.contains(text));
    }
    let ctx = harness.ctx.clone();
    let discard = Answer {
        keeps: false,
        is_remembered: false,
    };
    assert!(harness.state_mut().close_tools(&ctx, Some(discard)));
    // RG-212
    assert!(!root.join(CACHE).join("ansible-vault").exists());
    log.write(Event::Stopped);
    drop(harness);

    // Deuxième lancement : les réglages sont relus. Troisième : ils sont illisibles.
    let harness = open(folder(), 2, 900.0);
    harness.get_by_label("Settings");
    drop(harness);
    fs::write(root.join(SETTINGS_FILE), "not a setting").expect("fake settings");
    drop(open(folder(), 2, 900.0));

    // RG-277 : le chemin du projet est gardé dans la liste des scans, et nulle part ailleurs.
    let session = root.join(SESSION).join("trivy");
    assert!(all_contents(&session).contains(PROJECT));
    fs::remove_dir_all(&session).expect("fake list removed");
    let notes = root.join(SESSION).join("notes");
    assert!(all_contents(&notes).contains(NOTE));
    fs::remove_dir_all(&notes).expect("fake note removed");
    let contents = all_contents(root);
    for expected in [
        "INFO  started",
        "ERROR settings not saved",
        "DEBUG settings saved",
        "INFO  task done tool=trivy",
        "ERROR crashed at",
        "INFO  stopped",
        "WARN  settings unreadable",
    ] {
        assert!(contents.contains(expected), "{expected}\n{contents}");
    }
    for text in [
        MARKER,
        SECRET,
        VAULT_PASSWORD,
        VAULT_CONTENT,
        VAULT_DIGITS,
        VAULT_TYPED,
        PROJECT,
        NOTE,
    ] {
        assert!(!contents.contains(text), "{contents}");
    }
}
