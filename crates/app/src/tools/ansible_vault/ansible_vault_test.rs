use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::{
        Mutex,
        atomic::{AtomicUsize, Ordering},
        mpsc,
    },
    thread,
};

use eframe::egui::{
    Event as Input, Key, Modifiers, OutputCommand, PointerButton, Pos2, Rect, Shape,
    accesskit::Role, vec2,
};
use egui_kittest::{
    Harness, Node,
    kittest::{NodeT, Queryable},
};
use egui_phosphor::regular as icons;

use super::{
    domain::{encryption::encryption_test::seal, settings::OnClose},
    *,
};
use crate::{
    core::{
        settings::Settings,
        worker::{Cancel, Cancelled},
    },
    system::folder::{AppFolder, LOGS, folder_test::TestFolder},
    ui::{style, theme},
};

#[path = "ansible_vault_cache_test.rs"]
mod ansible_vault_cache_test;
#[path = "ansible_vault_editing_test.rs"]
mod ansible_vault_editing_test;
#[path = "ansible_vault_layout_test.rs"]
mod ansible_vault_layout_test;
#[path = "ansible_vault_list_test.rs"]
mod ansible_vault_list_test;

const CLEAR_LIMIT: usize = 1024 * 1024;
const ENCRYPTED_LIMIT: usize = 5 * CLEAR_LIMIT;
const PASSWORD: &str = "faux-mot-de-passe";
const FILE: &str = include_str!("test_vaults/file-1.1.txt");
const FILE_TEXT: &str = "utilisateur: test\nmot: valeur-fausse\n";
const NAMED: &str = include_str!("test_vaults/string-named.txt");
/// RG-547 : le bouton, selon la forme actuelle.
const FILE_FORM: &str = "Vault brut. Passer en « Valeur YAML »";
const VALUE_FORM: &str = "Valeur YAML. Passer en « Vault brut »";
const BINARY: &str = include_str!("test_vaults/binary.txt");

/// Le même vault, avec une étiquette.
fn with_label(vault: &str, label: &str) -> String {
    vault.replace(";1.1;AES256", &format!(";1.2;AES256;{label}"))
}

/// L'outil seul, dans la place que lui laisse l'appli à sa taille minimale (RG-04), avec un faux
/// presse-papiers pour les secrets.
struct Bench {
    harness: Harness<'static, VaultTool>,
    secrets: Rc<RefCell<Vec<String>>>,
    can_copy: Rc<Cell<bool>>,
    /// Le nombre de calculs lancés.
    runs: Arc<AtomicUsize>,
}

impl Bench {
    fn new() -> Self {
        Self::with(linked::run, &AppFolder::new(None), Language::French)
    }

    fn with(
        run: impl Fn(Request, &Cancel) -> Result<Report, Cancelled> + Send + Sync + 'static,
        folder: &AppFolder,
        language: Language,
    ) -> Self {
        let runs = Arc::new(AtomicUsize::new(0));
        let count = Arc::clone(&runs);
        let worker = Worker::new(move |request, cancel: &Cancel| {
            count.fetch_add(1, Ordering::Relaxed);
            run(request, cancel)
        });
        let secrets = Rc::new(RefCell::new(Vec::new()));
        let can_copy = Rc::new(Cell::new(true));
        let (copied, works) = (Rc::clone(&secrets), Rc::clone(&can_copy));
        let copy = move |text: &str| {
            if works.get() {
                copied.borrow_mut().push(text.to_owned());
            }
            works.get()
        };
        let logger = Arc::new(Logger::new(folder, &Settings::default()));
        let mut harness = Harness::builder()
            .with_size(vec2(852.0, 508.0))
            .with_step_dt(0.05)
            .with_max_steps(20)
            .with_context_setup(|ctx| {
                style::install(ctx);
                theme::install(ctx);
            })
            .build_ui_state(
                move |ui, tool: &mut VaultTool| tool.ui(ui, language),
                VaultTool::with(logger, folder.writable_root(), worker, Box::new(copy)),
            );
        harness.run();
        Self {
            harness,
            secrets,
            can_copy,
            runs,
        }
    }

    fn tool(&self) -> &VaultTool {
        self.harness.state()
    }

    fn clear(&self) -> &str {
        self.tool().clear.text()
    }

    /// Attend la fin du calcul, puis dessine son résultat.
    fn settle(&mut self) {
        for _ in 0..5000 {
            self.harness.run();
            if !self.tool().is_waiting() && self.tool().away.is_none() {
                self.harness.run();
                return;
            }
            thread::sleep(Duration::from_millis(1));
        }
        panic!("the computation never ends");
    }

    /// Une autre page remplace l'outil.
    fn leave(&mut self) {
        let ctx = self.harness.ctx.clone();
        self.harness.state_mut().hidden(&ctx);
    }

    fn click_with(&mut self, at: Pos2, button: PointerButton) {
        self.harness.hover_at(at);
        for pressed in [true, false] {
            self.harness.event(Input::PointerButton {
                pos: at,
                button,
                pressed,
                modifiers: Modifiers::NONE,
            });
        }
        self.harness.run();
    }

    /// Ouvre une valeur de la liste.
    fn open_value(&mut self, name: &str) {
        let row = self.harness.get_by_role_and_label(Role::Button, name);
        let at = row.rect().left_center() + vec2(40.0, 0.0);
        self.click_with(at, PointerButton::Primary);
    }

    fn click(&mut self, name: &str) {
        let at = self.harness.get_by_label(name).rect().center();
        self.click_with(at, PointerButton::Primary);
    }

    /// Le champ de ce nom.
    fn field<'a>(&'a self, name: &'a str) -> Node<'a> {
        let mut nodes = self.harness.get_all_by_label(name);
        let is_field = |role| {
            matches!(
                role,
                Role::Document | Role::PasswordInput | Role::TextInput | Role::MultilineTextInput
            )
        };
        nodes
            .rfind(|node| is_field(node.accesskit_node().role()))
            .expect("a field")
    }

    fn area(&self, name: &str) -> Rect {
        self.field(name).rect()
    }

    fn focus(&mut self, name: &str) {
        let at = self.area(name).left_top() + vec2(30.0, 12.0);
        self.click_with(at, PointerButton::Primary);
    }

    fn paste(&mut self, name: &str, text: &str) {
        self.focus(name);
        self.harness.event(Input::Paste(text.to_owned()));
        self.settle();
    }

    /// Remplace tout le texte d'un champ, même s'il a défilé.
    fn paste_over(&mut self, name: &str, text: &str) {
        self.select_all(name);
        self.harness.event(Input::Paste(text.to_owned()));
        self.settle();
    }

    fn select_all(&mut self, name: &str) {
        self.field(name).focus();
        self.harness.run();
        self.harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
        self.harness.run();
    }

    /// Le vault d'Ansible, ouvert.
    fn open(&mut self) {
        self.paste("Chiffré", FILE);
        self.paste("Mot de passe", PASSWORD);
        assert_eq!(self.clear(), FILE_TEXT);
    }

    /// Ce qui part dans le presse-papiers ordinaire pendant `act`.
    fn ordinary_copies(&mut self, act: impl FnOnce(&mut Self)) -> Vec<String> {
        // `run` ne garde que la dernière image : les copies sont relevées pendant qu'elles se font.
        let seen = Arc::new(Mutex::new(Vec::new()));
        let copies = Arc::clone(&seen);
        self.harness.ctx.on_end_pass(
            "copies",
            Arc::new(move |ui: &mut Ui| {
                ui.output(|output| {
                    for command in &output.commands {
                        if let OutputCommand::CopyText(text) = command {
                            copies.lock().expect("not poisoned").push(text.clone());
                        }
                    }
                });
            }),
        );
        act(self);
        seen.lock().expect("not poisoned").clone()
    }

    /// L'état affiché en haut de la page, avec son icône.
    fn has_state(&self, icon: &str, text: &str) -> bool {
        self.shows(&format!("{icon} {text}"))
    }

    fn shows(&self, part: &str) -> bool {
        fn contains(shape: &Shape, part: &str) -> bool {
            match shape {
                Shape::Text(text) => text.galley.text().contains(part),
                Shape::Vec(shapes) => shapes.iter().any(|shape| contains(shape, part)),
                _ => false,
            }
        }
        let shapes = &self.harness.output().shapes;
        shapes.iter().any(|clipped| contains(&clipped.shape, part))
    }
}

// F-38, RG-176 : le mot de passe tapé lettre par lettre lance un seul calcul, après la pause.
#[test]
fn typing_the_password_opens_the_vault_after_a_pause() {
    let mut bench = Bench::new();
    assert!(bench.shows("Coller un vault à gauche, ou un texte"));
    bench.paste("Chiffré", FILE);
    assert!(bench.shows("Mot de passe manquant"));
    bench.focus("Mot de passe");
    let before = bench.runs.load(Ordering::Relaxed);
    for letter in PASSWORD.chars() {
        bench.harness.event(Input::Text(letter.to_string()));
        bench.harness.step();
        bench.harness.step();
    }
    assert_eq!(bench.runs.load(Ordering::Relaxed), before);
    assert!(bench.shows("Saisie en cours…") && !bench.shows("Non à jour"));
    assert_eq!(bench.clear(), "");
    bench.settle();
    assert_eq!(bench.runs.load(Ordering::Relaxed), before + 1);
    assert_eq!(bench.clear(), FILE_TEXT);
    assert!(bench.shows("Déchiffré"));
    // « Chiffré » garde le vault collé, au caractère près.
    assert_eq!(bench.tool().encrypted.text(), FILE);
}

// RG-177, RG-201 : un vault collé qui ne s'ouvre pas retire le texte déjà affiché.
#[test]
fn a_wrong_password_shows_no_text() {
    let mut bench = Bench::new();
    bench.paste("Chiffré", NAMED);
    bench.paste("Mot de passe", &format!("{PASSWORD}x"));
    assert_eq!(bench.clear(), "");
    assert!(bench.shows("Déchiffrement impossible"));
    assert!(bench.shows("Mot de passe incorrect, ou vault modifié."));
    // Le mot de passe saisi reste en place.
    assert_eq!(
        bench.tool().password.text().chars().count(),
        PASSWORD.len() + 1
    );
    bench.click("Copier : Clair");
    assert!(bench.secrets.borrow().is_empty());
    bench.paste_over("Mot de passe", PASSWORD);
    assert_eq!(bench.clear(), "valeur-fausse");
    bench.paste_over("Chiffré", &seal(b"autre", "autre mot de passe"));
    assert_eq!(bench.clear(), "");
    assert!(bench.shows("Mot de passe incorrect, ou vault modifié."));
}

// RG-178, RG-181, RG-182 : les messages, sans jamais citer le texte collé (RG-15).
#[test]
fn each_problem_has_its_message() {
    let mut bench = Bench::new();
    bench.paste("Mot de passe", PASSWORD);
    for (text, message) in [
        ("faux-secret", "Ce texte n'est pas un vault."),
        (&FILE[..200], "Ce vault est incomplet ou endommagé."),
        (&format!("{FILE}{FILE}"), "Ce texte contient 2 vaults, mais"),
        (&FILE.replace(";1.1;", ";1.3;"), "Vault en version 1.3"),
        (&FILE.replace("AES256", "AES"), "Chiffrement AES :"),
    ] {
        bench.paste_over("Chiffré", text);
        assert!(bench.shows(message), "{message}");
        assert!(bench.shows("Déchiffrement impossible"), "{message}");
        assert!(!bench.shows("Ansible ne peut pas le lire"), "{message}");
    }
    bench.paste_over("Chiffré", &NAMED.replace('|', ">"));
    assert!(bench.shows("Ansible ne peut pas le lire"));
    assert_eq!(bench.clear(), "valeur-fausse");
}

// RG-179
#[test]
fn a_binary_content_only_shows_its_size() {
    let mut bench = Bench::new();
    bench.paste("Chiffré", BINARY);
    bench.paste("Mot de passe", PASSWORD);
    assert!(bench.shows("Ce contenu n'est pas du texte. Taille : 5 octets."));
    assert!(bench.shows("Déchiffré"));
    assert_eq!(bench.clear(), "");
}

// RG-195 : masqué, avec un bouton pour l'afficher. Les espaces sont signalés.
#[test]
fn the_password_is_masked_until_i_ask() {
    let mut bench = Bench::new();
    bench.paste("Mot de passe", PASSWORD);
    assert!(!bench.shows(PASSWORD));
    assert!(!bench.shows("Les espaces au début"));
    bench.click("Afficher le mot de passe");
    assert!(bench.shows(PASSWORD));
    bench.focus("Mot de passe");
    bench.harness.key_press(Key::End);
    // Un retour à la ligne collé avec le mot de passe devient une espace, puis est retiré.
    bench.harness.event(Input::Paste("\n".to_owned()));
    bench.settle();
    assert!(bench.shows("Les espaces au début"));
    bench.paste("Chiffré", FILE);
    assert_eq!(bench.clear(), FILE_TEXT);
    bench.click("Masquer le mot de passe");
    assert!(!bench.shows(PASSWORD));
}

// F-43, RG-198 : le bouton, le menu et `Ctrl` + `C` ne passent jamais par la copie ordinaire.
#[test]
fn a_secret_is_never_copied_the_ordinary_way() {
    let mut bench = Bench::new();
    bench.open();
    let copies = bench.ordinary_copies(|bench| {
        bench.click("Copier : Clair");
        bench.select_all("Clair");
        let at = bench.area("Clair").left_top() + vec2(60.0, 12.0);
        bench.click_with(at, PointerButton::Secondary);
        bench.click("Copier");
        // Le mot de passe affiché : sélection, copie, puis coupe.
        bench.click("Afficher le mot de passe");
        bench.focus("Mot de passe");
        bench
            .harness
            .key_press_modifiers(Modifiers::COMMAND, Key::A);
        bench.harness.run();
        bench.harness.event(Input::Copy);
        bench.harness.run();
        bench.harness.event(Input::Cut);
        bench.settle();
    });
    assert_eq!(copies, Vec::<String>::new());
    let expected = [FILE_TEXT, FILE_TEXT, PASSWORD, PASSWORD];
    assert_eq!(*bench.secrets.borrow(), expected);
    assert_eq!(bench.tool().password.text(), "");
}

// RG-218 : la copie ordinaire remplace celle qui échoue, et un message prévient.
#[test]
fn a_failed_private_copy_becomes_an_ordinary_one() {
    let mut bench = Bench::new();
    bench.open();
    bench.can_copy.set(false);
    let copies = bench.ordinary_copies(|bench| bench.click("Copier : Clair"));
    assert_eq!(copies, [FILE_TEXT]);
    assert!(bench.shows("Copié, mais sans protection"));
    bench.can_copy.set(true);
    bench.click("Copier : Clair");
    assert!(!bench.shows("Copié, mais sans protection"));
    assert_eq!(*bench.secrets.borrow(), [FILE_TEXT]);
}

// RG-216 : « Chiffré » se tape et se corrige. Le vault est relu après la pause.
#[test]
fn the_vault_is_an_ordinary_text() {
    let mut bench = Bench::new();
    bench.open();
    bench.focus("Chiffré");
    bench.harness.key_press(Key::End);
    bench.harness.run();
    let before = bench.runs.load(Ordering::Relaxed);
    bench.harness.event(Input::Text("zz".to_owned()));
    bench.harness.step();
    // Au bout de la première ligne.
    let typed = FILE.replace("AES256", "AES256zz");
    assert_eq!(bench.tool().encrypted.text(), typed);
    assert_eq!(bench.runs.load(Ordering::Relaxed), before);
    bench.settle();
    assert_eq!(bench.runs.load(Ordering::Relaxed), before + 1);
    assert!(bench.shows("Chiffrement AES256zz :"));
    for _ in 0..2 {
        bench.harness.key_press(Key::Backspace);
    }
    bench.settle();
    assert_eq!(bench.tool().encrypted.text(), FILE);
    assert_eq!(bench.clear(), FILE_TEXT);

    let copies = bench.ordinary_copies(|bench| bench.click("Copier : Chiffré"));
    assert_eq!(copies, [FILE]);
    assert!(bench.secrets.borrow().is_empty());
    // Coller insère : l'ancien vault est toujours là.
    bench.field("Chiffré").focus();
    bench.harness.run();
    bench
        .harness
        .key_press_modifiers(Modifiers::COMMAND, Key::A);
    bench.harness.key_press(Key::ArrowRight);
    bench.harness.run();
    bench.harness.event(Input::Paste(NAMED.to_owned()));
    bench.settle();
    assert_eq!(bench.tool().list.as_ref().map(List::len), Some(2));
    bench.paste_over("Chiffré", NAMED);
    assert_eq!(bench.clear(), "valeur-fausse");
}

// RG-125, RG-216 : un gros vault s'ouvre en lecture seule, et le cadenas le rend modifiable.
#[test]
fn a_big_vault_is_locked_until_i_ask() {
    let mut bench = Bench::new();
    let big = seal("ligne\n".repeat(15_000).as_bytes(), PASSWORD);
    bench.paste("Chiffré", &big);
    assert!(bench.shows("Le rendre modifiable"));
    bench.harness.event(Input::Text("z".to_owned()));
    bench.settle();
    assert!(bench.tool().encrypted.text() == big);
    bench.click("Lecture seule. Cliquer pour modifier. : Chiffré");
    bench.focus("Chiffré");
    bench.harness.event(Input::Text("z".to_owned()));
    bench.settle();
    assert_eq!(bench.tool().encrypted.text().len(), big.len() + 1);
}

// RG-219 : un champ en lecture seule réagit dès l'appui, même si le clic dure ou si la souris bouge.
#[test]
fn a_read_only_field_reacts_when_the_button_goes_down() {
    let mut bench = Bench::new();
    bench.open();
    bench.click("Modifiable. Cliquer pour passer en lecture seule. : Clair");
    for (held, moved) in [(2, 0.0), (30, 0.0), (2, 12.0)] {
        bench.focus("Chiffré");
        let at = bench.area("Clair").left_top() + vec2(30.0, 12.0);
        let button = |pressed, pos| Input::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let clear = Some(super::ui::clear_block::id());
        let focused = |bench: &Bench| bench.harness.ctx.memory(|memory| memory.focused());
        bench.harness.hover_at(at);
        bench.harness.event(button(true, at));
        bench.harness.run_steps(held);
        assert_eq!(focused(&bench), clear);
        let end = at + vec2(moved, 0.0);
        bench.harness.hover_at(end);
        bench.harness.run_steps(1);
        bench.harness.event(button(false, end));
        bench.harness.run();
        assert_eq!(focused(&bench), clear);
    }
}

// RG-222 : ni frappe, ni collage dans « Clair » tant que le vault n'est pas ouvert ou pas lisible.
#[test]
fn a_closed_vault_cannot_be_overwritten() {
    for (encrypted, password) in [(FILE, ""), (FILE, "faux"), ("faux", PASSWORD)] {
        let mut bench = Bench::new();
        bench.paste("Chiffré", encrypted);
        bench.paste("Mot de passe", password);
        bench.focus("Clair");
        bench.harness.event(Input::Text("x".to_owned()));
        bench.settle();
        bench.harness.event(Input::Paste("autre".to_owned()));
        bench.settle();
        assert_eq!(bench.clear(), "");
        assert_eq!(bench.tool().encrypted.text(), encrypted);
    }
}

// RG-203 : juste à la limite, puis un octet de trop. Le champ ne change pas.
#[test]
fn a_text_over_the_limit_is_refused() {
    let mut bench = Bench::new();
    bench.paste("Chiffré", &"a".repeat(ENCRYPTED_LIMIT));
    assert_eq!(bench.tool().encrypted.text().len(), ENCRYPTED_LIMIT);
    bench.paste_over("Chiffré", FILE);
    bench.paste_over("Chiffré", &"a".repeat(ENCRYPTED_LIMIT + 1));
    assert!(bench.shows("La limite est de 5 Mo."));
    assert_eq!(bench.tool().encrypted.text(), FILE);
    bench.paste("Mot de passe", PASSWORD);
    assert_eq!(bench.clear(), FILE_TEXT);
}

// Un texte clair de 1 Mo s'affiche sans être mis en page en entier.
#[test]
fn a_big_vault_opens() {
    let mut bench = Bench::new();
    let text = "ligne\n".repeat(170_000);
    bench.paste("Chiffré", &seal(text.as_bytes(), PASSWORD));
    bench.paste("Mot de passe", PASSWORD);
    assert!(bench.clear() == text);
    assert!(bench.shows("Déchiffré"));
}

// RG-147, RG-197 : quitter l'outil abandonne le calcul. Au retour, il est refait, sans rien perdre.
#[test]
fn leaving_the_tool_loses_nothing() {
    let mut bench = Bench::new();
    bench.paste("Chiffré", FILE);
    bench.focus("Mot de passe");
    bench.harness.event(Input::Text(PASSWORD.to_owned()));
    bench.harness.step();
    let ctx = bench.harness.ctx.clone();
    bench.harness.state_mut().hidden(&ctx);
    assert!(bench.tool().worker.waiting_for().is_none());
    bench.settle();
    assert_eq!(bench.clear(), FILE_TEXT);

    // Rien en cours : rien n'est refait.
    let before = bench.runs.load(Ordering::Relaxed);
    bench.harness.state_mut().hidden(&ctx);
    bench.settle();
    assert_eq!(bench.runs.load(Ordering::Relaxed), before);
    assert_eq!(bench.clear(), FILE_TEXT);
}

// RG-200 : tous les champs, et `Ctrl` + `Z` ne ramène rien.
#[test]
fn erasing_empties_everything_for_good() {
    let mut bench = Bench::new();
    bench.paste("Chiffré", &with_label(NAMED, "dev"));
    bench.paste("Mot de passe", PASSWORD);
    assert_eq!(bench.tool().label, "dev");
    bench.paste("Clair", "x");
    bench.click("Afficher le mot de passe");
    bench.click("Effacer");
    for name in ["Mot de passe", "Nom", "Chiffré", "Clair"] {
        bench.focus(name);
        bench
            .harness
            .key_press_modifiers(Modifiers::COMMAND, Key::Z);
        bench.settle();
    }
    let tool = bench.tool();
    for field in [&tool.encrypted, &tool.password, &tool.clear, &tool.name] {
        assert_eq!(field.text(), "");
    }
    assert!(tool.label.is_empty());
    assert!(tool.state == State::Nothing && !tool.is_password_shown);
    assert!(tool.known.original.is_none() && tool.known.made.is_none() && tool.saved.is_none());
    assert!(bench.shows("Coller un vault à gauche, ou un texte"));
}

// RG-146, RG-43 : au bout d'une seconde, « Annuler » apparaît. Le journal ne contient aucun texte.
#[test]
fn a_long_calculation_can_be_cancelled() {
    let root = TestFolder::new();
    let folder = AppFolder::new(Some(root.path().to_owned()));
    let is_slow = Arc::new(std::sync::atomic::AtomicBool::new(true));
    let slow = Arc::clone(&is_slow);
    let run = move |request, cancel: &Cancel| {
        while slow.load(Ordering::Relaxed) {
            cancel.check()?;
            thread::sleep(Duration::from_millis(1));
        }
        linked::run(request, cancel)
    };
    let mut bench = Bench::with(run, &folder, Language::French);
    bench.focus("Chiffré");
    bench.harness.event(Input::Paste(FILE.to_owned()));
    bench.harness.run();
    assert!(!bench.shows("Calcul en cours…"));
    thread::sleep(SLOW);
    bench.harness.run();
    // RG-507 : l'état aussi.
    assert!(bench.has_state(icons::HOURGLASS, "Calcul en cours…"));
    bench.click("Annuler");
    assert!(bench.shows("Calcul annulé.") && bench.has_state(icons::WARNING, "Non à jour"));
    assert_eq!(bench.tool().encrypted.text(), FILE);
    is_slow.store(false, Ordering::Relaxed);
    bench.click("Réessayer");
    bench.settle();
    assert!(bench.shows("Mot de passe manquant") && !bench.shows("Calcul annulé."));

    let logs = std::fs::read_dir(root.path().join(LOGS)).expect("log folder");
    let log: String = logs
        .map(|entry| std::fs::read_to_string(entry.expect("a file").path()).expect("a log"))
        .collect();
    assert!(
        log.contains("task cancelled tool=ansible_vault ms="),
        "{log}"
    );
    assert!(!log.contains("VAULT"), "{log}");
}

// RG-148 : un plantage du calcul laisse l'outil utilisable.
#[test]
fn a_crash_is_announced() {
    let (sender, receiver) = mpsc::channel::<()>();
    let receiver = Mutex::new(receiver);
    let run = move |request, cancel: &Cancel| {
        let has_crashed = receiver.lock().is_ok_and(|calls| calls.try_recv().is_err());
        assert!(!has_crashed, "a fake crash");
        linked::run(request, cancel)
    };
    let mut bench = Bench::with(run, &AppFolder::new(None), Language::French);
    bench.paste("Chiffré", FILE);
    assert!(bench.shows("Une erreur inattendue a interrompu le calcul."));
    sender.send(()).expect("still open");
    bench.click("Réessayer");
    bench.settle();
    assert!(bench.shows("Mot de passe manquant"));
}

// RG-138, RG-196, RG-215 : seules la taille des blocs et la vue sont retenues, jamais un contenu.
#[test]
fn only_the_sizes_are_kept() {
    let mut bench = Bench::new();
    bench.open();
    assert_eq!(bench.harness.state_mut().changed_settings(), None);
    // La marge de la carte, puis la moitié de la séparation.
    let edge = bench.area("Clair").left_center() - vec2(15.0, 0.0);
    bench.harness.drag_at(edge);
    bench.harness.run();
    for x in [20.0, 80.0] {
        bench.harness.hover_at(edge + vec2(x, 0.0));
        bench.harness.run();
    }
    bench.harness.drop_at(edge + vec2(80.0, 0.0));
    bench.harness.run();
    let section = bench.harness.state_mut().changed_settings();
    let section = section.expect("a changed size");
    let text = toml::to_string(&section).expect("valid TOML");
    assert!(
        text.contains("view = \"list\"\n\n[sizes]\ncolumns = ") && text.lines().count() == 9,
        "{text}"
    );

    let mut other = Bench::new();
    let tool = other.harness.state_mut();
    assert_eq!(tool.load_settings(&section), Ok(()));
    assert_eq!(tool.columns.size(), bench.tool().columns.size());
    assert_eq!(tool.changed_settings(), None);
    assert!(tool.load_settings(&toml::Value::Integer(1)).is_err());
    assert!(tool.has_settings_group());
}

// RG-60, RG-138 : à la taille minimale, tout tient dans la fenêtre, dans les deux langues.
#[test]
fn everything_fits_in_the_smallest_window() {
    for language in Language::ALL {
        let mut bench = Bench::with(linked::run, &AppFolder::new(None), language);
        let texts = Texts::of(language);
        bench.paste(&texts.password, &format!(" {PASSWORD}"));
        bench.paste(&texts.encrypted, &NAMED.replace('|', ">"));
        assert!(bench.shows(&texts.opened) && bench.shows(&texts.outer_space));
        let window = Rect::from_min_size(Pos2::ZERO, vec2(852.0, 508.0));
        let password = bench.area(&texts.password);
        for name in [&texts.encrypted, &texts.clear_text] {
            let area = bench.area(name);
            assert!(window.contains_rect(area), "{name} {area:?}");
            assert!(area.height() > 100.0, "{name} {area:?}");
            assert!(area.top() > password.bottom(), "{name} {area:?}");
        }
    }
}
