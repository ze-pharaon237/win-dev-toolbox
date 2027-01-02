//! La livraison 3 dans la page entière : le cache chiffré (F-48).

use std::{fs, path::PathBuf};

use super::*;
use crate::{
    system::folder::CACHE,
    tools::ansible_vault::domain::yaml::value_list::value_list_test::{file, value},
};

/// Un texte clair assez gros pour que le vault dépasse 1 Mo.
fn big_text() -> String {
    "faux-contenu\n".repeat(30_000)
}

/// Le fichier de trois valeurs, avec une quatrième assez grosse pour le cache.
fn big_file() -> String {
    file() + &value("gros: ", "", &big_text(), PASSWORD)
}

struct Disk {
    folder: TestFolder,
}

impl Disk {
    fn new() -> (Self, Bench) {
        let folder = TestFolder::new();
        let app = AppFolder::new(Some(folder.path().to_owned()));
        (
            Self { folder },
            Bench::with(linked::run, &app, Language::French),
        )
    }

    fn path(&self) -> PathBuf {
        self.folder.path().join(CACHE).join("ansible-vault")
    }

    fn has_cache(&self) -> bool {
        self.path().join("page.cache").exists()
    }
}

impl Bench {
    /// Part, et attend que tout soit écrit.
    fn leave_for_good(&mut self) {
        self.leave();
        self.harness.state_mut().worker.finish();
    }

    fn is_empty(&self) -> bool {
        let tool = self.tool();
        tool.encrypted.text().is_empty() && tool.clear.text().is_empty() && tool.list.is_none()
    }
}

// RG-210 : juste sous 1 Mo, rien n'est écrit. Au-dessus, le contenu part et revient.
#[test]
fn only_a_big_content_goes_to_the_cache() {
    let (disk, mut bench) = Disk::new();
    bench.open();
    bench.leave_for_good();
    assert!(!disk.has_cache() && bench.tool().away.is_none());

    let vault = seal(big_text().as_bytes(), PASSWORD);
    bench.paste_over("Chiffré", &vault);
    assert!(bench.clear() == big_text());
    let before = bench.runs.load(Ordering::Relaxed);
    bench.leave_for_good();
    assert!(disk.has_cache() && bench.is_empty());
    assert!(bench.tool().known.original.is_none() && bench.tool().saved.is_none());
    // Le mot de passe n'a pas bougé (RG-196).
    assert_eq!(bench.tool().password.text(), PASSWORD);
    bench.settle();
    // RG-212
    assert!(!disk.path().exists());
    assert!(bench.tool().encrypted.text() == vault && bench.clear() == big_text());
    assert!(bench.shows("Déchiffré"));
    // Rien n'est déchiffré de nouveau.
    assert_eq!(bench.runs.load(Ordering::Relaxed), before);
}

// RG-147, RG-196, RG-210 : une liste modifiée, quittée pendant la pause. Aucun texte sur le disque.
#[test]
fn a_changed_list_comes_back() {
    let (disk, mut bench) = Disk::new();
    bench.paste("Mot de passe", PASSWORD);
    bench.paste("Chiffré", &big_file());
    bench.open_value("mot");
    bench.select_all("mot, ligne 4");
    bench.harness.event(Input::Text("faux-repere".to_owned()));
    bench.harness.step();
    bench.leave_for_good();
    let bytes = fs::read(disk.path().join("page.cache")).expect("a cache");
    for text in ["faux-repere", "faux-contenu", PASSWORD, "ANSIBLE", "jeton"] {
        let mut parts = bytes.windows(text.len());
        assert!(!parts.any(|part| part == text.as_bytes()), "{text}");
    }
    // RG-199 : la réponse est prête, sans relire le cache.
    let closing = bench.harness.state_mut().closing(Language::French);
    assert!(closing.warning.is_some() && disk.has_cache());
    bench.settle();
    assert_eq!(bench.clear(), "faux-repere");
    assert!(bench.shows("Chiffré · 4 valeurs déchiffrées sur 4"));
    let list = bench.tool().list.as_ref().expect("a list");
    assert_eq!(list.text(0), Some("faux-repere"));
    assert!(bench.tool().encrypted.text() == list.write());
}

// RG-212 : reparti avant la fin du retour, puis revenu.
#[test]
fn leaving_twice_loses_nothing() {
    let (disk, mut bench) = Disk::new();
    bench.paste("Mot de passe", PASSWORD);
    bench.paste("Chiffré", &big_file());
    for _ in 0..3 {
        bench.leave();
        bench.harness.step();
        bench.leave();
    }
    bench.harness.state_mut().worker.finish();
    assert!(disk.has_cache());
    bench.settle();
    assert!(bench.tool().encrypted.text() == big_file() && !disk.path().exists());
    assert!(bench.shows("4 valeurs déchiffrées sur 4"));
}

// RG-212 : supprimé à la fermeture. Si un autre outil l'empêche, le contenu est toujours là.
#[test]
fn closing_removes_the_cache() {
    let (disk, mut bench) = Disk::new();
    bench.paste("Chiffré", &big_file());
    bench.leave_for_good();
    assert!(disk.has_cache());
    let ctx = bench.harness.ctx.clone();
    assert!(bench.harness.state_mut().close(&ctx, None));
    assert!(!disk.path().exists());
    bench.settle();
    assert!(bench.tool().encrypted.text() == big_file());
}

// RG-211, RG-212 : après un arrêt brutal, supprimé au lancement, sans ouvrir l'outil.
#[test]
fn a_leftover_cache_is_removed_at_startup() {
    let (disk, mut bench) = Disk::new();
    bench.paste("Chiffré", &big_file());
    bench.leave_for_good();
    // Un arrêt brutal ne passe pas par `close`.
    drop(bench);
    assert!(disk.has_cache());
    let app = AppFolder::new(Some(disk.folder.path().to_owned()));
    let logger = crate::test_bench::logger(&app);
    drop(VaultTool::new(logger, app.writable_root()));
    assert!(!disk.path().exists());
}

// RG-213 : disque plein, tout reste en mémoire. Cache abîmé : un message, et une page vide.
#[test]
fn a_broken_cache_is_handled() {
    let (disk, mut bench) = Disk::new();
    bench.paste("Chiffré", &big_file());
    fs::create_dir_all(disk.path().join("writing.tmp")).expect("fake full disk");
    bench.leave_for_good();
    assert!(!disk.has_cache());
    bench.settle();
    assert!(bench.tool().encrypted.text() == big_file());

    fs::remove_dir(disk.path().join("writing.tmp")).expect("free disk");
    bench.leave_for_good();
    fs::write(disk.path().join("page.cache"), "abîmé").expect("a damaged cache");
    bench.settle();
    assert!(bench.is_empty() && bench.tool().label_passwords.is_empty());
    assert!(bench.shows("Le contenu mis de côté est illisible"));
    bench.paste("Clair", "x");
    assert!(!bench.shows("Le contenu mis de côté est illisible"));
}

const DISCARD: Answer = Answer {
    keeps: false,
    is_remembered: false,
};
const KEEP: Answer = Answer {
    keeps: true,
    is_remembered: true,
};

impl Disk {
    fn kept(&self) -> Option<String> {
        fs::read_to_string(self.folder.path().join("session/ansible-vault/page.txt")).ok()
    }

    fn passwords(&self) -> Option<String> {
        let path = self
            .folder
            .path()
            .join("session/ansible-vault/passwords.json");
        fs::read_to_string(path).ok()
    }

    /// L'appli est rouverte.
    fn open_again(&self) -> Bench {
        let app = AppFolder::new(Some(self.folder.path().to_owned()));
        let mut bench = Bench::with(linked::run, &app, Language::French);
        bench.settle();
        bench
    }
}

impl Bench {
    fn close(&mut self, answer: Option<Answer>) {
        let ctx = self.harness.ctx.clone();
        assert!(self.harness.state_mut().close(&ctx, answer));
    }

    fn closing(&mut self) -> Closing {
        self.harness.state_mut().closing(Language::French)
    }
}

// F-49, RG-230 : gardé, « Chiffré » revient, modifications comprises. Le mot de passe est à ressaisir.
#[test]
fn a_kept_page_comes_back_without_its_password() {
    for text in [file(), big_file()] {
        let (disk, mut bench) = Disk::new();
        assert!(!bench.closing().asks);
        bench.harness.state_mut().settings.keep_password = false;
        bench.paste("Mot de passe", PASSWORD);
        bench.paste("Chiffré", &text);
        bench.open_value("mot");
        bench.paste_over("mot, ligne 4", "faux-repere");
        // Même quitté, et même si le contenu est dans le cache.
        bench.leave_for_good();
        let closing = bench.closing();
        assert!(closing.asks && closing.warning.is_none());
        bench.close(Some(KEEP));
        assert_eq!(bench.tool().settings.on_close, OnClose::Keep);
        let kept = disk.kept().expect("a kept page");
        assert!(!kept.contains(PASSWORD) && !kept.contains("faux-repere"));
        assert!(!disk.path().exists() && disk.passwords().is_none());

        let mut bench = disk.open_again();
        assert!(bench.tool().encrypted.text() == kept);
        assert!(bench.shows("Mot de passe manquant"));
        bench.paste("Mot de passe", PASSWORD);
        let list = bench.tool().list.as_ref().expect("a list");
        assert_eq!(list.text(0), Some("faux-repere"));
        // RG-233
        bench.click("Effacer");
        assert_eq!(disk.kept(), None);
    }
}

// RG-162, RG-230 : « Ne pas conserver » supprime. Sans avoir affiché l'outil, « Demander » garde.
#[test]
fn a_page_is_removed_only_when_i_say_so() {
    let (disk, mut bench) = Disk::new();
    bench.paste("Chiffré", FILE);
    bench.close(Some(Answer {
        is_remembered: false,
        ..KEEP
    }));
    assert_eq!(disk.kept().as_deref(), Some(FILE));
    let app = AppFolder::new(Some(disk.folder.path().to_owned()));
    let logger = crate::test_bench::logger(&app);
    let mut hidden = VaultTool::new(logger, app.writable_root());
    assert_eq!(hidden.closing(Language::French), Closing::default());
    assert!(hidden.close(&Context::default(), None) && disk.kept().is_some());
    disk.open_again().close(Some(DISCARD));
    assert_eq!(disk.kept(), None);
}

// RG-231, RG-232 : un texte quelconque n'est jamais gardé, et une modification non chiffrée prévient.
#[test]
fn only_a_vault_is_kept() {
    let (disk, mut bench) = Disk::new();
    bench.harness.state_mut().settings.on_close = OnClose::Keep;
    bench.paste("Chiffré", "faux-secret");
    bench.close(None);
    assert_eq!(disk.kept(), None);
    bench.paste_over("Chiffré", FILE);
    bench.paste("Mot de passe", PASSWORD);
    bench.select_all("Clair");
    bench.harness.event(Input::Text("x".to_owned()));
    bench.harness.step();
    assert!(bench.closing().warning.is_some());
    bench.settle();
    assert_eq!(bench.closing(), Closing::default());
    bench.harness.state_mut().settings.on_close = OnClose::Discard;
    assert!(bench.closing().warning.is_some());
}

// RG-234 : la limite et le délai suivent les réglages.
#[test]
fn the_limit_and_the_delay_can_change() {
    let mut bench = Bench::new();
    let settings = &mut bench.harness.state_mut().settings;
    settings.max_text_kb = 25;
    settings.update_delay_ms = 0;
    bench.paste("Clair", &"a".repeat(25 * 1024 + 1));
    assert!(bench.shows("La limite est de 25 Ko."));
    bench.focus("Clair");
    bench.harness.event(Input::Text("x".to_owned()));
    bench.harness.step();
    assert!(bench.tool().due.is_none());
}

// RG-236, RG-237 : les mots de passe reviennent, pour un vault seul et pour plusieurs étiquettes.
#[test]
fn kept_passwords_open_everything() {
    let labelled =
        value("a: ", "dev", "un", PASSWORD) + &value("b: ", "prod", "deux", "autre-faux");
    for encrypts in [true, false] {
        let (disk, mut bench) = Disk::new();
        bench.harness.state_mut().settings.encrypt_password = encrypts;
        bench.paste("Chiffré", &labelled);
        bench.paste("dev (1)", PASSWORD);
        bench.paste("prod (1)", "autre-faux");
        bench.close(Some(KEEP));
        let kept = disk.passwords().expect("kept passwords");
        assert_eq!(kept.contains(PASSWORD), !encrypts);
        assert_eq!(kept.contains("autre-faux"), !encrypts);

        let mut bench = disk.open_again();
        assert!(bench.shows("2 valeurs déchiffrées sur 2"));
        bench.paste_over("Chiffré", FILE);
        // RG-732 : ce vault n'a pas d'étiquette.
        bench.paste("Mot de passe", PASSWORD);
        assert_eq!(bench.clear(), FILE_TEXT);
        bench.close(Some(KEEP));
        let mut bench = disk.open_again();
        assert_eq!(bench.clear(), FILE_TEXT);
        assert_eq!(bench.closing().warning, None);
        bench.close(Some(DISCARD));
        assert!(disk.kept().is_none() && disk.passwords().is_none());
    }
}

// RG-239 : un changement de réglage qui a échoué est repris à la fermeture, même sans ouvrir l'outil.
#[test]
fn closing_applies_the_password_settings() {
    let (disk, mut bench) = Disk::new();
    bench.open();
    bench.harness.state_mut().settings.encrypt_password = false;
    bench.close(Some(KEEP));
    let is_clear = || disk.passwords().map(|kept| kept.contains(PASSWORD));
    assert_eq!(is_clear(), Some(true));
    for (keeps, expected) in [(true, Some(false)), (false, None)] {
        let tool = bench.harness.state_mut();
        tool.was_shown = false;
        tool.settings.encrypt_password = true;
        tool.settings.keep_password = keeps;
        bench.close(None);
        assert_eq!(is_clear(), expected);
        assert!(disk.kept().is_some());
    }
}
