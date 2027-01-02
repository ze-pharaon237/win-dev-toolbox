//! Une note qui demande le PIN de Windows (F-85, evol-0006, livraison 2). Windows est remplacé.

use std::sync::{Mutex, PoisonError};

use super::{
    domain::{notes::protection::Protection, settings::PinDelay},
    notepad_notes_test::with_notes,
    notepad_saving_test::{file, notes, reopen, seconds},
    ui::notes::note_actions::NoteAction,
    *,
};
use crate::system::{
    user_secret::REFUSED,
    windows_identity::{Method, Obstacle, Verification},
};

const MARKER: &str = "faux-texte-repere";
const IDENTITY_ITEM: &str = "Chiffrer avec l'authentification Windows";

fn french() -> &'static Texts {
    Texts::of(Language::French)
}

/// Le faux Windows : ce qu'il répond pour chaque méthode, dans l'ordre de `Method::ALL`, et ses demandes.
#[derive(Clone)]
struct FakeWindows {
    answers: Arc<Mutex<[Verification; 2]>>,
    asked: Arc<Mutex<Vec<(Method, String)>>>,
}

fn rank(method: Method) -> usize {
    Method::ALL
        .iter()
        .position(|one| *one == method)
        .expect("a known method")
}

/// La fenêtre du choix sait ce qui est disponible.
fn has_methods(tool: &NotepadTool) -> bool {
    let choice = tool.encryption.method_choice.as_ref();
    choice.is_some_and(|choice| choice.obstacles.is_some())
}

impl FakeWindows {
    fn install(bench: &mut Bench) -> Self {
        let windows = Self {
            answers: Arc::new(Mutex::new([Verification::Accepted; 2])),
            asked: Arc::default(),
        };
        let tool = bench.harness.state_mut();
        let fake = windows.clone();
        tool.encryption.ask = Arc::new(move |method, _, message| {
            let mut asked = fake.asked.lock().unwrap_or_else(PoisonError::into_inner);
            asked.push((method, message.to_owned()));
            fake.answer(method)
        });
        let fake = windows.clone();
        tool.encryption.find_obstacle = Arc::new(move |method| match fake.answer(method) {
            Verification::Impossible(obstacle) => Some(obstacle),
            _ => None,
        });
        bench.harness.run_steps(2);
        windows
    }

    fn answer(&self, method: Method) -> Verification {
        self.answers.lock().unwrap_or_else(PoisonError::into_inner)[rank(method)]
    }

    /// Les deux méthodes répondent la même chose.
    fn answers(&self, answer: Verification) {
        *self.answers.lock().expect("answers") = [answer; 2];
    }

    fn method_answers(&self, method: Method, answer: Verification) {
        self.answers.lock().expect("answers")[rank(method)] = answer;
    }

    fn asked(&self) -> usize {
        self.asked.lock().expect("questions").len()
    }

    fn last_method(&self) -> Option<Method> {
        let asked = self.asked.lock().expect("questions");
        asked.last().map(|(method, _)| *method)
    }
}

impl Bench {
    fn mode(&self, id: NoteId) -> Protection {
        self.list().protection(id)
    }

    fn is_locked(&self, id: NoteId) -> bool {
        self.harness.state().is_locked(id)
    }

    /// Windows a répondu, et tout est enregistré.
    fn after_windows(&mut self) {
        self.wait(|tool| tool.encryption.check.is_none());
        self.settle();
        self.wait(|tool| tool.encryption.locking.is_empty());
        self.harness.run_steps(4);
    }

    fn choose_item(&mut self, name: &str, item: &str) {
        let row = self.note_row(name);
        self.choose(row, item);
        self.after_windows();
    }

    /// La fenêtre du choix de la méthode, une fois les méthodes connues.
    fn choose_method(&mut self, method: Method) {
        self.wait(has_methods);
        self.harness.run_steps(4);
        self.click(french().method_name(method));
        self.click("Chiffrer");
        self.after_windows();
    }

    fn set_method(&mut self, name: &str, method: Method) {
        self.choose_item(name, "Chiffrer");
        self.click(IDENTITY_ITEM);
        self.choose_method(method);
    }

    fn set_hello(&mut self, name: &str) {
        self.set_method(name, Method::Hello);
    }

    /// Le texte n'est plus en mémoire, et « Déverrouiller » est affiché.
    fn assert_locked(&self, id: NoteId) {
        assert!(self.is_locked(id));
        assert!(self.has("Déverrouiller"));
        assert!(!self.harness.state().loaded().any(|note| note.id == id));
    }

    /// Plus que le délai d'enregistrement.
    fn let_it_save(&mut self) {
        self.harness.run_steps(seconds(2.5));
        self.settle();
    }

    /// Des heures en une image.
    fn pass(&mut self, seconds: f64) {
        let now = self.harness.ctx.input(|input| input.time);
        self.harness.input_mut().time = Some(now + seconds);
        self.harness.run_steps(4);
        self.settle();
    }
}

/// Une note avec cette méthode, enregistrée et déverrouillée.
fn with_method(folder: &TestFolder, method: Method) -> (Bench, FakeWindows) {
    let mut bench = with_notes(folder, &[MARKER]);
    let windows = FakeWindows::install(&mut bench);
    bench.set_method("Note 1", method);
    (bench, windows)
}

fn with_hello(folder: &TestFolder) -> (Bench, FakeWindows) {
    with_method(folder, Method::Hello)
}

fn reopened(folder: &TestFolder) -> (Bench, FakeWindows) {
    reopened_with(folder, Method::Hello)
}

/// La même, après avoir relancé l'appli.
fn reopened_with(folder: &TestFolder, method: Method) -> (Bench, FakeWindows) {
    let (mut bench, _) = with_method(folder, method);
    assert_eq!(bench.close(), (None, true));
    drop(bench);
    let mut bench = reopen(folder);
    let windows = FakeWindows::install(&mut bench);
    (bench, windows)
}

// RG-522, RG-539 : une seule ligne au clic droit, puis trois boutons, dans l'ordre et dans la fenêtre à sa
// taille minimale, dans les deux langues. Annuler ne demande rien à Windows.
#[test]
fn one_window_offers_both_modes() {
    for language in [Language::French, Language::English] {
        let texts = Texts::of(language);
        let folder = TestFolder::new();
        let mut bench = Bench::with(&folder.app_folder(), language, Arc::new(|| {}));
        bench.click(&texts.new_note_help);
        let windows = FakeWindows::install(&mut bench);
        let row = bench.note_row(&texts.note_name(1));
        bench.click_with(row, PointerButton::Secondary, Modifiers::NONE);
        assert!(!bench.has(&texts.encrypt_with_windows));
        bench.click(&texts.encrypt);
        for text in [
            &texts.encrypt_loss,
            &texts.encrypt_file_help,
            &texts.encrypt_with_windows_help,
        ] {
            assert!(bench.has(text));
        }
        let title = bench.rect(&texts.encrypt_title);
        let buttons = [
            &texts.encrypt_file,
            &texts.encrypt_with_windows,
            &texts.common().cancel,
        ];
        let buttons = buttons.map(|name| bench.rect(name));
        assert!(title.top() > 0.0 && buttons[0].bottom() < 508.0);
        assert!(buttons[0].left() >= title.left());
        assert!(buttons[0].right() < buttons[1].left() && buttons[1].right() < buttons[2].left());
        bench.press(Modifiers::NONE, Key::Escape);
        bench.after_windows();
        assert!(!bench.has(&texts.encrypt_title));
        assert_eq!((bench.mode(1), windows.asked()), (Protection::None, 0));
    }
}

// RG-522, RG-758 : l'authentification s'ajoute à une note déjà chiffrée.
#[test]
fn the_authentication_can_be_added_later() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &[MARKER]);
    let windows = FakeWindows::install(&mut bench);
    bench.choose_item("Note 1", "Chiffrer");
    bench.click("Chiffrer le fichier");
    bench.after_windows();
    assert_eq!((bench.mode(1), windows.asked()), (Protection::Encrypted, 0));
    bench.choose_item("Note 1", IDENTITY_ITEM);
    bench.choose_method(Method::Password);
    assert_eq!((bench.mode(1), windows.asked()), (Protection::Password, 1));
    assert_eq!(windows.last_method(), Some(Method::Password));
}

// RG-758 : une méthode indisponible est grisée, avec sa raison, et l'autre est déjà choisie. La fenêtre tient
// dans la plus petite taille de l'appli, dans les deux langues.
#[test]
fn an_impossible_method_is_greyed_with_its_reason() {
    for language in [Language::French, Language::English] {
        let texts = Texts::of(language);
        let folder = TestFolder::new();
        let mut bench = Bench::with(&folder.app_folder(), language, Arc::new(|| {}));
        bench.click(&texts.new_note_help);
        let windows = FakeWindows::install(&mut bench);
        for obstacle in [
            Obstacle::NotConfigured,
            Obstacle::Disabled,
            Obstacle::Absent,
            Obstacle::OldWindows,
            Obstacle::Failed,
        ] {
            windows.method_answers(Method::Hello, Verification::Impossible(obstacle));
            let ctx = bench.harness.ctx.clone();
            bench.harness.state_mut().choose_method(&ctx, 1);
            bench.wait(has_methods);
            bench.harness.run_steps(4);
            let radio = |method| bench.harness.get_by_label(texts.method_name(method));
            let [hello, password] = Method::ALL.map(radio);
            assert!(hello.accesskit_node().is_disabled());
            assert!(!password.accesskit_node().is_disabled());
            let is_chosen = password.accesskit_node().toggled();
            assert_eq!(is_chosen, Some(eframe::egui::accesskit::Toggled::True));
            assert!(bench.has(texts.obstacle(obstacle)) && bench.has(&texts.password_help));
            let title = bench.rect(&texts.encrypt_with_windows_title);
            let (cancel, encrypt) = (&texts.common().cancel, &texts.encrypt);
            assert!(title.top() > 0.0 && title.right() <= bench.rect(cancel).right());
            assert!(bench.rect(encrypt).right() < bench.rect(cancel).left());
            bench.press(Modifiers::NONE, Key::Escape);
            bench.harness.run_steps(2);
            assert!(!bench.has(&texts.encrypt_with_windows_title));
        }
        // Aucune : rien à choisir, et « Chiffrer » est grisé.
        windows.answers(Verification::Impossible(Obstacle::Disabled));
        let ctx = bench.harness.ctx.clone();
        bench.harness.state_mut().choose_method(&ctx, 1);
        bench.wait(has_methods);
        bench.harness.run_steps(4);
        let encrypt = bench.harness.get_by_label(&texts.encrypt);
        assert!(encrypt.accesskit_node().is_disabled());
        assert_eq!((bench.mode(1), windows.asked()), (Protection::None, 0));
    }
}

// F-100, RG-759 : retenue avec la note, et redemandée à l'ouverture suivante. Le message la nomme.
#[test]
fn each_method_is_kept_with_the_note() {
    for (method, mode, mark) in [
        (Method::Hello, Protection::Hello, "windows-pin"),
        (Method::Password, Protection::Password, "windows-password"),
    ] {
        let folder = TestFolder::new();
        let (mut bench, windows) = reopened_with(&folder, method);
        assert!(file(&folder, 1).contains(&format!("encrypted: {mark}\n")));
        bench.assert_locked(1);
        assert_eq!(bench.mode(1), mode);
        assert!(bench.has(french().locked_note(method)));
        bench.click("Déverrouiller");
        bench.after_windows();
        assert_eq!(windows.last_method(), Some(method));
        assert_eq!(bench.text(), MARKER);
    }
}

// RG-764 : la méthode de la note ne peut plus servir. L'autre est proposée, pour cette fois, et la note garde
// la sienne.
#[test]
fn the_other_method_opens_the_note() {
    for (method, mode) in [
        (Method::Hello, Protection::Hello),
        (Method::Password, Protection::Password),
    ] {
        let folder = TestFolder::new();
        let (mut bench, windows) = reopened_with(&folder, method);
        let refusal = Verification::Impossible(Obstacle::Disabled);
        windows.method_answers(method, refusal);
        bench.click("Déverrouiller");
        bench.after_windows();
        assert!(bench.has(&french().identity_problem(method, refusal)));
        bench.click("Annuler");
        bench.after_windows();
        bench.assert_locked(1);
        assert_eq!(windows.asked(), 1);

        bench.click("Déverrouiller");
        bench.after_windows();
        bench.click(french().use_method(method.other()));
        bench.after_windows();
        assert_eq!(windows.last_method(), Some(method.other()));
        assert_eq!((bench.text().as_str(), bench.mode(1)), (MARKER, mode));
    }
}

// RG-527 : retirer l'authentification, ou tout le chiffrement, la demande même si la note est déverrouillée.
#[test]
fn leaving_the_authentication_always_asks_for_it() {
    for (item, mode) in [
        ("Retirer l'authentification Windows", Protection::Encrypted),
        ("Retirer le chiffrement", Protection::None),
    ] {
        let folder = TestFolder::new();
        let (mut bench, windows) = with_hello(&folder);
        assert!(!bench.is_locked(1));
        windows.answers(Verification::Cancelled);
        bench.choose_item("Note 1", item);
        bench.let_it_save();
        assert_eq!((bench.mode(1), windows.asked()), (Protection::Hello, 2));
        assert!(!file(&folder, 1).contains(MARKER));
        windows.answers(Verification::Accepted);
        bench.choose_item("Note 1", item);
        bench.let_it_save();
        assert_eq!((bench.mode(1), windows.asked()), (mode, 3));
        assert_eq!(bench.text(), MARKER);
    }
}

// RG-526 : verrouillée au lancement, déverrouillée une fois, puis utilisée comme une autre.
#[test]
fn the_note_opens_once_i_am_recognized() {
    let folder = TestFolder::new();
    let (mut bench, windows) = reopened(&folder);
    bench.assert_locked(1);
    bench.click("Déverrouiller");
    bench.after_windows();
    assert_eq!(bench.text(), MARKER);
    assert_eq!(
        *windows.asked.lock().expect("questions"),
        [(Method::Hello, "Note « Note 1 »".to_owned())]
    );
    bench.type_text(" suite");
    bench.let_it_save();
    assert!(!file(&folder, 1).contains(MARKER) && !file(&folder, 1).contains("suite"));

    // Un autre onglet, puis libérée de la mémoire : rien n'est redemandé.
    bench.click("Nouvelle note");
    bench.harness.state_mut().memory = Some(0);
    bench.let_it_save();
    assert!(!bench.harness.state().others.contains_key(&1));
    bench.harness.state_mut().memory = None;
    let row = bench.note_row("Note 1");
    bench.click_at(row);
    bench.settle();
    assert!(bench.text().starts_with(MARKER));

    // Fermer la note la verrouille.
    bench.click("Fermer : Note 1");
    bench.let_it_save();
    assert!(bench.is_locked(1));
    let row = bench.note_row("Note 1");
    bench.click_at(row);
    bench.settle();
    bench.assert_locked(1);
    assert_eq!(windows.asked(), 1);
}

// RG-526, RG-527, RG-763, RG-764 : sans réponse positive, rien ne change et la raison est affichée.
#[test]
fn a_refusal_changes_nothing() {
    let impossible = Verification::Impossible;
    for method in Method::ALL {
        let folder = TestFolder::new();
        let (mut bench, windows) = reopened_with(&folder, method);
        let (before, mode) = (file(&folder, 1), bench.mode(1));
        for answer in [
            Verification::Cancelled,
            Verification::TooManyTries,
            impossible(Obstacle::NotConfigured),
            impossible(Obstacle::Failed),
        ] {
            windows.answers(answer);
            for item in [
                "Déverrouiller",
                "Exporter",
                "Dupliquer",
                "Retirer l'authentification Windows",
                "Retirer le chiffrement",
            ] {
                let asked = windows.asked();
                if item == "Déverrouiller" {
                    bench.click(item);
                    bench.after_windows();
                } else {
                    bench.choose_item("Note 1", item);
                }
                assert_eq!(windows.asked(), asked + 1, "{item}");
                bench.assert_locked(1);
                assert_eq!(bench.mode(1), mode);
                assert_eq!(bench.list().iter().count(), 1);
                assert!(bench.harness.state().exports.asked.is_none());
                let problem = french().identity_problem(method, answer);
                let is_told = answer != Verification::Cancelled;
                assert_eq!(bench.has(&problem), is_told, "{item}");
                // Aucune des deux ne marche : il n'y a rien à proposer.
                assert!(!bench.has(&french().other_method_title));
            }
        }
        assert_eq!(file(&folder, 1), before);
    }
}

// RG-759 : une note ne se verrouille pas avec une méthode qui vient d'échouer, et l'autre n'est pas proposée.
#[test]
fn a_failed_method_does_not_encrypt() {
    for answer in [
        Verification::Cancelled,
        Verification::TooManyTries,
        Verification::Impossible(Obstacle::Failed),
    ] {
        let folder = TestFolder::new();
        let mut bench = with_notes(&folder, &[MARKER]);
        let windows = FakeWindows::install(&mut bench);
        // Disponible au moment du choix, puis refusée.
        let answers = Arc::clone(&windows.answers);
        bench.harness.state_mut().encryption.ask = Arc::new(move |method, _, _| {
            answers.lock().expect("answers")[rank(method)] = answer;
            answer
        });
        bench.set_hello("Note 1");
        bench.let_it_save();
        assert_eq!(bench.mode(1), Protection::None);
        assert!(file(&folder, 1).contains(MARKER));
        assert!(!bench.has(&french().other_method_title));
    }
}

// RG-527 : une fois reconnu, chaque action a lieu. Seule « Déverrouiller » ouvre la note.
#[test]
fn being_recognized_allows_one_action() {
    let folder = TestFolder::new();
    let (mut bench, windows) = reopened(&folder);
    bench.choose_item("Note 1", "Exporter");
    assert!(bench.harness.state().exports.asked.is_some());
    assert!(bench.is_locked(1));
    bench.click("Annuler");

    bench.choose_item("Note 1", "Dupliquer");
    bench.let_it_save();
    assert_eq!(bench.text(), MARKER);
    assert_eq!(bench.mode(2), Protection::Hello);
    assert!(bench.is_locked(1) && !bench.is_locked(2));
    assert!(!file(&folder, 2).contains(MARKER));

    bench.choose_item("Note 1", "Retirer l'authentification Windows");
    assert_eq!(bench.mode(1), Protection::Encrypted);
    assert!(!file(&folder, 1).contains(MARKER));
    assert_eq!(windows.asked(), 3);
    let row = bench.note_row("Note 1");
    bench.click_at(row);
    bench.settle();
    assert_eq!(bench.text(), MARKER);
}

// RG-522, RG-527 : la note affichée comme verrouillée se rouvre en clair.
#[test]
fn the_encryption_of_a_locked_note_can_be_removed() {
    let folder = TestFolder::new();
    let (mut bench, _) = reopened(&folder);
    bench.choose_item("Note 1", "Retirer le chiffrement");
    assert_eq!(bench.mode(1), Protection::None);
    assert_eq!(bench.text(), MARKER);
    assert!(file(&folder, 1).contains(MARKER));
}

// RG-527 : son nom est lisible, le changer ne demande rien.
#[test]
fn renaming_and_removing_ask_nothing() {
    let folder = TestFolder::new();
    let (mut bench, windows) = reopened(&folder);
    let ctx = bench.harness.ctx.clone();
    let tool = bench.harness.state_mut();
    tool.act_on_notes(&ctx, NoteAction::Rename(1, "Autre".to_owned()), french());
    bench.let_it_save();
    assert!(file(&folder, 1).contains("name: Autre"));
    bench.assert_locked(1);
    bench.choose_item("Autre", "Supprimer");
    assert_eq!(bench.list().iter().count(), 0);
    bench.click("Annuler");
    bench.settle();
    bench.assert_locked(1);
    assert_eq!(windows.asked(), 0);
}

// RG-526, RG-567 : « Verrouiller », puis le délai, avec des changements en cours. Rien n'est perdu, et
// Windows ne demande jamais rien pour enregistrer.
#[test]
fn locking_saves_what_i_typed() {
    let folder = TestFolder::new();
    let (mut bench, windows) = with_hello(&folder);
    bench.type_text(" un");
    bench.choose_item("Note 1", "Verrouiller");
    bench.assert_locked(1);
    bench.click("Déverrouiller");
    bench.after_windows();
    assert_eq!(bench.text(), format!("{MARKER} un"));

    bench.harness.state_mut().settings.pin_delay = PinDelay::Hour;
    bench.type_text(" deux");
    bench.pass(3500.0);
    assert!(!bench.is_locked(1));
    bench.type_text(" trois");
    bench.pass(200.0);
    bench.after_windows();
    bench.assert_locked(1);
    assert_eq!(windows.asked(), 2);
    bench.click("Déverrouiller");
    bench.after_windows();
    assert_eq!(bench.text(), format!("{MARKER} un deux trois"));
}

// RG-567 : avec l'enregistrement manuel, mes changements vont dans la copie de secours, chiffrée.
#[test]
fn locking_without_automatic_saving_keeps_a_backup() {
    let folder = TestFolder::new();
    let (mut bench, _) = with_hello(&folder);
    bench.let_it_save();
    let before = file(&folder, 1);
    bench.harness.state_mut().settings.saves_notes = false;
    bench.type_text(" suite");
    bench.choose_item("Note 1", "Verrouiller");
    bench.assert_locked(1);
    assert_eq!(file(&folder, 1), before);
    let backup = notes(&folder).join("unsaved").join("1.ngbmd");
    let backup = std::fs::read_to_string(backup).expect("a backup");
    assert!(!backup.contains("suite"));
    bench.click("Déverrouiller");
    bench.after_windows();
    assert_eq!(bench.text(), format!("{MARKER} suite"));
    assert!(bench.note().keeping.is_waiting_for_me());
}

// RG-567 : si l'enregistrement échoue, la note reste ouverte plutôt que de perdre son texte.
#[test]
fn a_note_that_cannot_be_saved_stays_open() {
    let folder = TestFolder::new();
    let (mut bench, _) = with_hello(&folder);
    bench.let_it_save();
    bench.paste(REFUSED);
    bench.choose_item("Note 1", "Verrouiller");
    bench.let_it_save();
    assert!(!bench.is_locked(1));
    assert!(bench.text().contains(REFUSED));
    assert_eq!(bench.note().keeping.failure(), Some(Failure::NotEncrypted));
}

// RG-528 : le mode changé à la main dans l'en-tête. La partie chiffrée le contredit, et c'est elle qui compte.
#[test]
fn a_changed_header_still_asks_for_my_identity() {
    for (method, mark, written) in [
        (Method::Hello, "windows-pin", "windows"),
        (Method::Password, "windows-password", "windows"),
        (Method::Password, "windows-password", "windows-pin"),
        (Method::Hello, "windows-pin", "windows-password"),
    ] {
        let folder = TestFolder::new();
        let (mut bench, _) = with_method(&folder, method);
        assert_eq!(bench.close(), (None, true));
        drop(bench);
        let changed = file(&folder, 1).replace(
            &format!("encrypted: {mark}"),
            &format!("encrypted: {written}"),
        );
        std::fs::write(notes(&folder).join("1.ngbmd"), changed).expect("written");
        let mut bench = reopen(&folder);
        let windows = FakeWindows::install(&mut bench);
        bench.assert_locked(1);
        bench.click("Déverrouiller");
        bench.after_windows();
        assert_eq!((bench.text().as_str(), windows.asked()), (MARKER, 1));
        assert_eq!(bench.mode(1), Protection::with(method));
    }
}

// RG-530 : seulement le nom d'une note verrouillée. Le résultat suit le verrou.
#[test]
fn a_locked_note_is_not_searched() {
    let folder = TestFolder::new();
    let (mut bench, _) = reopened(&folder);
    let search = |bench: &mut Bench, text: &str| {
        bench.harness.state_mut().searches.everywhere.text = text.to_owned();
        bench.harness.run_steps(3);
        bench.wait(|tool| tool.searches.everywhere.found.is_some());
        bench.harness.run_steps(2);
        bench.harness.state().searches.everywhere.found.clone()
    };
    assert_eq!(search(&mut bench, MARKER), Some(BTreeMap::new()));
    bench.click("Déverrouiller");
    bench.after_windows();
    let found = Some(BTreeMap::from([(1, 1)]));
    assert_eq!(search(&mut bench, MARKER), found);
    bench.choose_item("Note 1", "Verrouiller");
    assert_eq!(search(&mut bench, MARKER), Some(BTreeMap::new()));
    search(&mut bench, "Note");
    assert!(bench.has("Déverrouiller"));
    bench.note_row("Note 1");
}

// RG-567 : le nom de chaque délai.
#[test]
fn every_delay_has_a_name() {
    let names = |language| PinDelay::ALL.map(|delay| Texts::of(language).delay_name(delay));
    let french = [
        "1 heure", "4 heures", "8 heures", "1 jour", "2 jours", "7 jours", "30 jours",
    ];
    assert_eq!(names(Language::French), french);
    let english = [
        "1 hour", "4 hours", "8 hours", "1 day", "2 days", "7 days", "30 days",
    ];
    assert_eq!(names(Language::English), english);
}

/// Ceux des fichiers de l'appli, journal et index compris, qui contiennent le texte repère.
fn in_clear(folder: &std::path::Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(folder).expect("a folder").flatten() {
        let path = entry.path();
        if path.is_dir() {
            found.extend(in_clear(&path));
        } else {
            let bytes = std::fs::read(&path).expect("a file");
            if String::from_utf8_lossy(&bytes).contains(MARKER) {
                found.push(path);
            }
        }
    }
    found
}

// RG-522 à RG-524 : toute la vie d'une note, dans chaque mode, sans jamais rien écrire en clair.
#[test]
fn nothing_is_ever_written_in_clear() {
    for method in [None, Some(Method::Hello), Some(Method::Password)] {
        let folder = TestFolder::new();
        let mut bench = with_notes(&folder, &[MARKER]);
        FakeWindows::install(&mut bench);
        bench.let_it_save();
        assert!(!in_clear(folder.path()).is_empty());
        if let Some(method) = method {
            bench.set_method("Note 1", method);
        } else {
            bench.choose_item("Note 1", "Chiffrer");
            bench.click("Chiffrer le fichier");
        }
        bench.let_it_save();
        let check = |step: &str| {
            assert_eq!(in_clear(folder.path()), Vec::<PathBuf>::new(), "{step}");
        };
        check("encrypted");
        bench.type_text(" suite");
        bench.let_it_save();
        check("changed");
        bench.choose_item("Note 1", "Dupliquer");
        bench.let_it_save();
        check("duplicated");
        bench.choose_item("Note 1", "Supprimer");
        bench.let_it_save();
        check("removed");
        bench.click("Annuler");
        bench.let_it_save();
        check("restored");
        assert_eq!(bench.close(), (None, true));
        drop(bench);
        check("closed");
        let mut bench = reopen(&folder);
        FakeWindows::install(&mut bench);
        if method.is_some() {
            bench.choose_item("Note 1", "Retirer l'authentification Windows");
        } else {
            bench.choose_item("Note 1", IDENTITY_ITEM);
            bench.choose_method(Method::Hello);
        }
        bench.let_it_save();
        check("other mode");
        bench.choose_item("Note 1", "Retirer le chiffrement");
        bench.let_it_save();
        assert_eq!(in_clear(folder.path()), [notes(&folder).join("1.ngbmd")]);
    }
}
