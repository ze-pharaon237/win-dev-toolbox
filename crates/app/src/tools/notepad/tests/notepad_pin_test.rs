//! Une note qui demande le PIN de Windows (F-85, evol-0006, livraison 2). Windows est remplacé.

use std::sync::{Mutex, PoisonError};

use super::{
    domain::{notes::protection::Protection, settings::PinDelay},
    notepad_notes_test::with_notes,
    notepad_saving_test::{file, notes, reopen, seconds},
    ui::notes::note_actions::NoteAction,
    *,
};
use crate::system::{user_secret::REFUSED, windows_pin::Verification};

const MARKER: &str = "faux-texte-repere";
const PIN_ITEM: &str = "Chiffrer avec le PIN de Windows";

fn french() -> &'static Texts {
    Texts::of(Language::French)
}

/// Le faux Windows : sa réponse, et les messages qu'il a affichés.
#[derive(Clone)]
struct FakeWindows {
    answer: Arc<Mutex<Verification>>,
    messages: Arc<Mutex<Vec<String>>>,
}

impl FakeWindows {
    fn install(bench: &mut Bench) -> Self {
        let windows = Self {
            answer: Arc::new(Mutex::new(Verification::Accepted)),
            messages: Arc::default(),
        };
        let (answer, messages) = (windows.answer.clone(), windows.messages.clone());
        let tool = bench.harness.state_mut();
        tool.encryption.has_pin = true;
        tool.encryption.ask_pin = Arc::new(move |_, message| {
            let mut messages = messages.lock().unwrap_or_else(PoisonError::into_inner);
            messages.push(message.to_owned());
            *answer.lock().unwrap_or_else(PoisonError::into_inner)
        });
        bench.harness.run_steps(2);
        windows
    }

    fn answers(&self, answer: Verification) {
        *self.answer.lock().expect("an answer") = answer;
    }

    fn asked(&self) -> usize {
        self.messages.lock().expect("messages").len()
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
        self.wait(|tool| tool.encryption.pin.is_none());
        self.settle();
        self.wait(|tool| tool.encryption.locking.is_empty());
        self.harness.run_steps(4);
    }

    fn choose_item(&mut self, name: &str, item: &str) {
        let row = self.note_row(name);
        self.choose(row, item);
        self.after_windows();
    }

    fn set_pin(&mut self, name: &str) {
        self.choose_item(name, "Chiffrer");
        self.click(PIN_ITEM);
        self.after_windows();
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

/// Une note avec PIN, enregistrée et déverrouillée.
fn with_pin(folder: &TestFolder) -> (Bench, FakeWindows) {
    let mut bench = with_notes(folder, &[MARKER]);
    let windows = FakeWindows::install(&mut bench);
    bench.set_pin("Note 1");
    (bench, windows)
}

/// La même, après avoir relancé l'appli.
fn reopened(folder: &TestFolder) -> (Bench, FakeWindows) {
    let (mut bench, _) = with_pin(folder);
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
        assert!(!bench.has(&texts.encrypt_with_pin));
        bench.click(&texts.encrypt);
        for text in [
            &texts.encrypt_loss,
            &texts.encrypt_file_help,
            &texts.encrypt_with_pin_help,
        ] {
            assert!(bench.has(text));
        }
        let title = bench.rect(&texts.encrypt_title);
        let buttons = [
            &texts.encrypt_file,
            &texts.encrypt_with_pin,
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

// RG-522, RG-539 : le PIN s'ajoute à une note déjà chiffrée, avec la même description.
#[test]
fn the_pin_can_be_added_later() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &[MARKER]);
    let windows = FakeWindows::install(&mut bench);
    bench.choose_item("Note 1", "Chiffrer");
    bench.click("Chiffrer le fichier");
    bench.after_windows();
    assert_eq!((bench.mode(1), windows.asked()), (Protection::Encrypted, 0));
    bench.choose_item("Note 1", PIN_ITEM);
    assert!(bench.has(&french().encrypt_loss) && bench.has(&french().encrypt_with_pin_help));
    assert!(!bench.has("Chiffrer le fichier"));
    bench.click(PIN_ITEM);
    bench.after_windows();
    assert_eq!((bench.mode(1), windows.asked()), (Protection::Pin, 1));
}

// RG-527 : retirer le PIN, ou tout le chiffrement, le demande même si la note est déverrouillée.
#[test]
fn leaving_the_pin_always_asks_for_it() {
    for (item, mode) in [
        ("Ne plus demander le PIN", Protection::Encrypted),
        ("Retirer le chiffrement", Protection::None),
    ] {
        let folder = TestFolder::new();
        let (mut bench, windows) = with_pin(&folder);
        assert!(!bench.is_locked(1));
        windows.answers(Verification::Cancelled);
        bench.choose_item("Note 1", item);
        bench.let_it_save();
        assert_eq!((bench.mode(1), windows.asked()), (Protection::Pin, 2));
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
fn the_note_opens_with_the_pin() {
    let folder = TestFolder::new();
    let (mut bench, windows) = reopened(&folder);
    bench.assert_locked(1);
    assert!(bench.has(&french().locked_note));
    bench.click("Déverrouiller");
    bench.after_windows();
    assert_eq!(bench.text(), MARKER);
    assert_eq!(
        *windows.messages.lock().expect("messages"),
        ["Note « Note 1 »"]
    );
    bench.type_text(" suite");
    bench.let_it_save();
    assert!(!file(&folder, 1).contains(MARKER) && !file(&folder, 1).contains("suite"));

    // Un autre onglet, puis libérée de la mémoire : le PIN n'est pas redemandé.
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

// RG-526, RG-527, RG-529 : sans réponse positive, rien ne change et la raison est affichée.
#[test]
fn a_refused_pin_changes_nothing() {
    let folder = TestFolder::new();
    let (mut bench, windows) = reopened(&folder);
    let before = file(&folder, 1);
    for (answer, message) in [
        (Verification::Cancelled, None),
        (
            Verification::NotConfigured,
            Some(french().pin_problem(Verification::NotConfigured)),
        ),
        (
            Verification::TooManyTries,
            Some(french().pin_problem(Verification::TooManyTries)),
        ),
        (
            Verification::Unavailable,
            Some(french().pin_problem(Verification::Unavailable)),
        ),
    ] {
        windows.answers(answer);
        for item in [
            "Déverrouiller",
            "Exporter",
            "Dupliquer",
            "Ne plus demander le PIN",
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
            assert_eq!(bench.mode(1), Protection::Pin);
            assert_eq!(bench.list().iter().count(), 1);
            assert!(bench.harness.state().exports.asked.is_none());
            for text in [
                french().pin_problem(Verification::NotConfigured),
                french().pin_problem(Verification::TooManyTries),
                french().pin_problem(Verification::Unavailable),
            ] {
                assert_eq!(bench.has(text), Some(text) == message, "{item}");
            }
        }
    }
    assert_eq!(file(&folder, 1), before);
}

// RG-529 : la note reste en clair tant que Windows n'a pas de PIN.
#[test]
fn a_note_waits_for_a_pin_to_exist() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &[MARKER]);
    let windows = FakeWindows::install(&mut bench);
    windows.answers(Verification::NotConfigured);
    bench.set_pin("Note 1");
    bench.let_it_save();
    assert!(bench.has(french().pin_problem(Verification::NotConfigured)));
    assert_eq!(bench.mode(1), Protection::None);
    assert!(file(&folder, 1).contains(MARKER));
}

// RG-529 : avant Windows 11, le choix est grisé.
#[test]
fn the_pin_needs_windows_11() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &[MARKER]);
    bench.harness.state_mut().encryption.has_pin = false;
    bench.choose_item("Note 1", "Chiffrer");
    let item = bench.harness.get_by_label(PIN_ITEM);
    assert!(item.accesskit_node().is_disabled());
    let place = item.rect().center();
    bench.harness.hover_at(place);
    bench.harness.run_steps(seconds(2.0));
    assert!(bench.has(&french().pin_needs_windows_11));
}

// RG-527 : une fois le PIN accepté, chaque action a lieu. Seule « Déverrouiller » ouvre la note.
#[test]
fn an_accepted_pin_allows_one_action() {
    let folder = TestFolder::new();
    let (mut bench, windows) = reopened(&folder);
    bench.choose_item("Note 1", "Exporter");
    assert!(bench.harness.state().exports.asked.is_some());
    assert!(bench.is_locked(1));
    bench.click("Annuler");

    bench.choose_item("Note 1", "Dupliquer");
    bench.let_it_save();
    assert_eq!(bench.text(), MARKER);
    assert_eq!(bench.mode(2), Protection::Pin);
    assert!(bench.is_locked(1) && !bench.is_locked(2));
    assert!(!file(&folder, 2).contains(MARKER));

    bench.choose_item("Note 1", "Ne plus demander le PIN");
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
fn renaming_and_removing_need_no_pin() {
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

// RG-526, RG-567 : « Verrouiller », puis le délai, avec des changements en cours. Rien n'est perdu, et le
// PIN n'est jamais demandé pour enregistrer.
#[test]
fn locking_saves_what_i_typed() {
    let folder = TestFolder::new();
    let (mut bench, windows) = with_pin(&folder);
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
    let (mut bench, _) = with_pin(&folder);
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
    let (mut bench, _) = with_pin(&folder);
    bench.let_it_save();
    bench.paste(REFUSED);
    bench.choose_item("Note 1", "Verrouiller");
    bench.let_it_save();
    assert!(!bench.is_locked(1));
    assert!(bench.text().contains(REFUSED));
    assert_eq!(bench.note().keeping.failure(), Some(Failure::NotEncrypted));
}

// RG-528 : le mode changé à la main dans l'en-tête. La partie chiffrée le contredit.
#[test]
fn a_changed_header_still_asks_for_the_pin() {
    let folder = TestFolder::new();
    let (mut bench, _) = with_pin(&folder);
    assert_eq!(bench.close(), (None, true));
    drop(bench);
    let changed = file(&folder, 1).replace("encrypted: windows-pin", "encrypted: windows");
    std::fs::write(notes(&folder).join("1.ngbmd"), changed).expect("written");
    let mut bench = reopen(&folder);
    let windows = FakeWindows::install(&mut bench);
    bench.assert_locked(1);
    assert_eq!(bench.mode(1), Protection::Pin);
    bench.click("Déverrouiller");
    bench.after_windows();
    assert_eq!((bench.text().as_str(), windows.asked()), (MARKER, 1));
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

// RG-522 à RG-524 : toute la vie d'une note, dans les deux modes, sans jamais rien écrire en clair.
#[test]
fn nothing_is_ever_written_in_clear() {
    for has_pin in [false, true] {
        let folder = TestFolder::new();
        let mut bench = with_notes(&folder, &[MARKER]);
        FakeWindows::install(&mut bench);
        bench.let_it_save();
        assert!(!in_clear(folder.path()).is_empty());
        if has_pin {
            bench.set_pin("Note 1");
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
        let other = if has_pin {
            "Ne plus demander le PIN"
        } else {
            PIN_ITEM
        };
        bench.choose_item("Note 1", other);
        if !has_pin {
            bench.click(PIN_ITEM);
            bench.after_windows();
        }
        bench.let_it_save();
        check("other mode");
        bench.choose_item("Note 1", "Retirer le chiffrement");
        bench.let_it_save();
        assert_eq!(in_clear(folder.path()), [notes(&folder).join("1.ngbmd")]);
    }
}
