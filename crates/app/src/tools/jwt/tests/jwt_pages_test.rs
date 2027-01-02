//! Les pages à l'écran : panneau, anciens tokens, reprise et tailles.

use std::path::PathBuf;

use eframe::egui::{accesskit::Toggled, pos2};

use super::*;
use crate::{
    core::calculation_settings::{SIZES, size_in_bytes},
    system::folder::{CACHE, SESSION},
    tools::Answer,
};

const KEY: &str = "fake-marker-key";
const KEEP: Answer = Answer {
    keeps: true,
    is_remembered: false,
};
const DISCARD: Answer = Answer {
    keeps: false,
    is_remembered: false,
};

fn token(number: usize) -> String {
    token_with(&format!("{{\"n\":{number}}}"))
}

impl Bench {
    pub(super) fn in_folder(folder: &TestFolder) -> Self {
        Self::with(Worker::new(analysis::run), &folder.app_folder())
    }

    fn names(&self) -> Vec<&str> {
        let entries = self.tool().session.list.iter();
        entries.map(|entry| entry.name.as_str()).collect()
    }

    /// Le nom de la page affichée.
    fn current(&self) -> &str {
        let list = &self.tool().session.list;
        &list.get(list.current).expect("a page").name
    }

    fn row(&self, name: &str) -> Pos2 {
        let label = format!("{name} : ");
        let mut rows = self.harness.get_all_by_role(Role::Button);
        let row = rows.find(|node| {
            let name = node.accesskit_node().label();
            name.is_some_and(|name| name.starts_with(&label))
        });
        row.expect("row of the page").rect().center()
    }

    /// La place d'un texte dessiné, par exemple le titre d'un bloc.
    pub(super) fn title(&self, wanted: &str) -> Rect {
        let shapes = &self.harness.output().shapes;
        let title = shapes.iter().find_map(|clipped| match &clipped.shape {
            Shape::Text(text) if text.galley.text() == wanted => Some(text.visual_bounding_rect()),
            _ => None,
        });
        title.expect("a painted text")
    }

    fn open(&mut self, name: &str) {
        let at = self.row(name);
        self.click_at(at);
        self.settle();
    }

    fn double_click(&mut self, at: Pos2) {
        // Loin du clic précédent, pour ne pas en faire un triple.
        self.harness.run_steps(20);
        self.harness.hover_at(at);
        for pressed in [true, false, true, false] {
            self.press_mouse(at, PointerButton::Primary, pressed);
            self.harness.step();
        }
        self.harness.run();
    }

    fn drag(&mut self, from: Pos2, to: Pos2) {
        self.harness.run_steps(20);
        self.harness.hover_at(from);
        self.harness.run();
        self.press_mouse(from, PointerButton::Primary, true);
        self.harness.run();
        self.harness.hover_at(to);
        self.harness.run();
        self.press_mouse(to, PointerButton::Primary, false);
        self.harness.run();
    }

    /// Clic droit sur une page, puis un choix du menu.
    fn choose_for(&mut self, name: &str, item: &str) {
        let at = self.row(name);
        self.harness.hover_at(at);
        for pressed in [true, false] {
            self.press_mouse(at, PointerButton::Secondary, pressed);
        }
        self.harness.run();
        self.click(item);
    }

    /// Ferme l'outil comme l'appli.
    pub(super) fn close(&mut self, answer: Option<Answer>) -> bool {
        let ctx = self.harness.ctx.clone();
        self.harness.state_mut().close(&ctx, answer)
    }

    pub(super) fn closing(&mut self) -> Closing {
        self.harness.state_mut().closing(Language::French)
    }

    /// Laisse passer le délai d'enregistrement (RG-133), puis attend le disque.
    fn wait_for_saving(&mut self) {
        for _ in 0..200 {
            self.harness.run();
            if !self.tool().is_dirty() {
                self.harness.state_mut().worker.finish();
                self.harness.run();
                return;
            }
            thread::sleep(Duration::from_millis(10));
        }
        panic!("never saved");
    }

    /// Les réglages de l'outil, dans leur page.
    fn show_settings(tool: JwtTool) -> ToolWindow<JwtTool> {
        let window = WindowBuilder::new().size(852.0, 700.0);
        window.build(tool, |ui, tool: &mut JwtTool| {
            show_all_settings(ui, tool, Language::French);
        })
    }
}

/// RG-695
fn switch(harness: &mut ToolWindow<JwtTool>, name: &str) {
    harness.get_by_role_and_label(Role::Switch, name).click();
    harness.run();
}

fn files(folder: &TestFolder) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    for name in [CACHE, SESSION] {
        let entries = fs::read_dir(folder.path().join(name).join("jwt"));
        let entries = entries.into_iter().flatten().flatten();
        paths.extend(entries.map(|entry| entry.path()));
    }
    paths
}

pub(super) fn is_on_disk(folder: &TestFolder, text: &str) -> bool {
    files(folder).into_iter().any(|path| {
        let bytes = fs::read(path).unwrap_or_default();
        bytes
            .windows(text.len())
            .any(|part| part == text.as_bytes())
    })
}

// RG-115 à RG-117, RG-132 : chaque token a sa page, et changer de page ne perd rien.
#[test]
fn each_token_has_its_page() {
    let folder = TestFolder::new();
    let mut bench = Bench::in_folder(&folder);
    assert_eq!(bench.names(), ["Token 1"]);
    assert!(bench.shows("vide"));
    let content = format!("{{\"exp\":{EXPIRY}}}");
    bench.paste("Token", &token_with(&content));
    assert!(bench.shows("HS256 · en cours"));
    bench.paste("Signature", KEY);

    bench.click("Nouveau");
    assert_eq!(bench.current(), "Token 2");
    // RG-132 : la première page n'est plus en mémoire.
    assert!(bench.tool().is_empty() && bench.tool().secret.text().is_empty());
    bench.paste("Token", &token(2));

    bench.open("Token 1");
    assert_eq!(bench.tool().token.text(), token_with(&content));
    assert_eq!(bench.tool().secret.text(), KEY);
    assert_eq!(
        bench.tool().content.text(),
        format!("{{\n  \"exp\": {EXPIRY}\n}}")
    );
    bench.open("Token 2");
    assert_eq!(bench.tool().token.text(), token(2));
    assert!(bench.shows("HS256 · sans expiration"));

    // Rouvrir une page ne la modifie pas : rien à enregistrer.
    assert!(!bench.tool().is_dirty());
}

// RG-116, RG-163 : le menu d'une page.
#[test]
fn a_page_can_be_renamed_copied_pinned_and_deleted() {
    let folder = TestFolder::new();
    let mut bench = Bench::in_folder(&folder);
    bench.paste("Token", &token(1));
    bench.click("Nouveau");
    bench.paste("Token", &token(2));

    bench.choose_for("Token 1", "Dupliquer");
    assert_eq!(bench.names(), ["Token 1", "Token 1 (copie)", "Token 2"]);
    assert_eq!(bench.current(), "Token 1 (copie)");
    assert_eq!(bench.tool().token.text(), token(1));
    bench.paste_over("Token", &token(3));
    bench.open("Token 1");
    assert_eq!(bench.tool().token.text(), token(1));

    bench.choose_for("Token 2", "Renommer");
    bench
        .harness
        .key_press_modifiers(Modifiers::COMMAND, Key::A);
    bench.harness.run();
    bench.harness.event(Input::Text("Client A".to_owned()));
    bench.harness.run();
    bench.harness.key_press(Key::Enter);
    bench.harness.run();
    assert_eq!(bench.names()[2], "Client A");
    // Échap abandonne.
    bench.choose_for("Client A", "Renommer");
    bench.harness.event(Input::Text("x".to_owned()));
    bench.harness.run();
    bench.harness.key_press(Key::Escape);
    bench.harness.run();
    assert_eq!(bench.names()[2], "Client A");

    // Une page qui n'est pas affichée s'épingle aussi. Elle va dans `session/` (RG-131).
    bench.choose_for("Client A", "Épingler");
    bench.settle();
    assert_eq!(bench.names(), ["Client A", "Token 1", "Token 1 (copie)"]);
    bench.wait_for_saving();
    assert!(folder.path().join("session/jwt/2.json").exists());

    // Supprimer une page épinglée demande confirmation, une autre non.
    bench.choose_for("Client A", "Supprimer");
    assert!(bench.shows("Supprimer cette page épinglée ?"));
    bench.click("Annuler");
    assert_eq!(bench.names().len(), 3);
    bench.choose_for("Client A", "Supprimer");
    bench.click("Supprimer");
    assert_eq!(bench.names(), ["Token 1", "Token 1 (copie)"]);
    bench.choose_for("Token 1", "Supprimer");
    assert_eq!(bench.names(), ["Token 1 (copie)"]);
    assert_eq!(bench.tool().token.text(), token(3));
    // La dernière page supprimée laisse une page vide.
    bench.choose_for("Token 1 (copie)", "Supprimer");
    assert_eq!(bench.names(), ["Token 1"]);
    assert!(bench.tool().is_empty());
}

// RG-118, RG-130, RG-164 : un token collé par-dessus un autre, et le retour en arrière.
#[test]
fn a_replaced_token_stays_in_the_list_of_its_page() {
    let mut bench = Bench::new();
    bench.paste("Token", &token(1));
    // Le même token, avec un retour à la ligne : rien à retenir.
    bench.paste_over("Token", &format!("{}\n", token(1)));
    assert!(bench.tool().old_tokens.is_empty());

    bench.paste_over("Contenu", r#"{"n":"changed"}"#);
    bench.paste_over("Token", &token(2));
    assert_eq!(bench.names(), ["Token 1"]);
    assert_eq!(bench.tool().original, Some(token(2)));

    bench.now.set(bench.now.get() + 5 * 60);
    bench.click("Anciens (1)");
    assert!(bench.shows("il y a 5 min"));
    bench.harness.key_press(Key::Escape);
    bench.harness.run();
    bench.now.set(bench.now.get() + 25 * 3600);
    bench.click("Anciens (1)");
    let date = DateTime::from_timestamp(EXPIRY - 48 * 60, 0).expect("valid date");
    let date = date.with_timezone(&chrono::Local).format("%Y-%m-%d %H:%M");
    let end = "ZmF1c3Nl";
    assert!(
        bench.shows(&format!("{date}   …{end}")),
        "{:?}",
        bench.painted()
    );

    // Il revient avec ses modifications, et l'autre prend sa place.
    bench.click(&format!("{date}   …{end}"));
    assert!(bench.tool().content.text().contains("changed"));
    let original = bench.tool().original.as_deref().expect("original token");
    assert_eq!(original.trim(), token(1));
    assert_eq!(bench.tool().old_tokens.iter().len(), 1);
    bench.click("Anciens (1)");
    bench.click(&format!("Supprimer : maintenant   …{end}"));
    assert!(bench.tool().old_tokens.is_empty());
}

// RG-130 : vingt au plus, les plus vieux partent.
#[test]
fn only_the_last_twenty_tokens_are_listed() {
    let mut bench = Bench::new();
    for number in 0..22 {
        bench.paste_over("Token", &token(number));
    }
    let old: Vec<&str> = bench
        .tool()
        .old_tokens
        .iter()
        .map(|old| old.draft.token.as_str())
        .collect();
    assert_eq!(old.len(), 20);
    assert_eq!(old[0], token(20));
    assert_eq!(old[19], token(1));
}

// RG-122, RG-134 : fermer puis rouvrir redonne les mêmes pages, dans le même ordre.
#[test]
fn everything_is_found_after_a_restart() {
    let folder = TestFolder::new();
    let mut bench = Bench::in_folder(&folder);
    bench.paste("Token", &token(1));
    bench.paste_over("Token", &token(2));
    // Un JSON inachevé, et un cadenas fermé (RG-143).
    bench.paste_over("Contenu", r#"{"n":"#);
    bench.click(&format!("{UNLOCKED} : En-tête"));
    bench.click("Nouveau");
    bench.click("Nouveau");
    bench.paste("Token", &token(3));
    bench.open("Token 1");
    assert!(bench.close(Some(KEEP)));

    let mut bench = Bench::in_folder(&folder);
    bench.settle();
    assert_eq!(bench.names(), ["Token 1", "Token 2", "Token 3"]);
    assert_eq!(bench.current(), "Token 1");
    assert_eq!(bench.tool().content.text(), r#"{"n":"#);
    assert_eq!(bench.tool().original, Some(token(2)));
    assert_eq!(bench.tool().old_tokens.iter().len(), 1);
    assert!(bench.tool().header.is_locked());
    assert!(!bench.shows("ne s'est pas fermée normalement"));

    // « Ne pas conserver » : plus rien, même dans l'index.
    assert!(bench.close(Some(DISCARD)));
    assert!(!is_on_disk(&folder, &token(3)));
    assert!(!is_on_disk(&folder, "HS256"));
    let bench = Bench::in_folder(&folder);
    assert_eq!(bench.names(), ["Token 1"]);
    assert!(bench.tool().is_empty());
}

// RG-133, RG-134 : l'appli est tuée deux secondes après une saisie, avec chacun des trois choix.
#[test]
fn a_killed_app_loses_nothing() {
    for on_close in [OnClose::Ask, OnClose::Keep, OnClose::Discard] {
        let folder = TestFolder::new();
        let mut bench = Bench::in_folder(&folder);
        bench.harness.state_mut().settings.on_close = on_close;
        let start = Instant::now();
        bench.focus("Token");
        bench.harness.event(Input::Text(token(1)));
        bench.wait_for_saving();
        assert!(start.elapsed() < Duration::from_secs(2), "{on_close:?}");
        drop(bench);

        let mut bench = Bench::in_folder(&folder);
        bench.settle();
        assert_eq!(bench.tool().token.text(), token(1), "{on_close:?}");
        let restored =
            "L'application ne s'est pas fermée normalement. La dernière session a été rouverte.";
        let message = bench.title(restored).center().y;
        let cross = bench.harness.get_by_label("Masquer ce message").rect();
        assert!(
            (cross.center().y - message).abs() <= 2.0,
            "{cross:?} {message}"
        );
        bench.click("Masquer ce message");
        assert!(!bench.shows("ne s'est pas fermée normalement"));
    }
}

// RG-133 : deux secondes au plus, même si la frappe continue et qu'aucun calcul n'a eu lieu.
#[test]
fn typing_without_a_pause_is_saved_in_time() {
    let folder = TestFolder::new();
    let mut bench = Bench::in_folder(&folder);
    // Comme une frappe qui repousse sans cesse le calcul (RG-129).
    bench.harness.state_mut().settings.update_delay_ms = 60_000;
    let start = Instant::now();
    bench.focus("Token");
    bench.harness.event(Input::Text(token(1)));
    bench.wait_for_saving();
    assert!(bench.tool().due.is_some());
    assert!(start.elapsed() < Duration::from_secs(2));
    assert!(is_on_disk(&folder, &token(1)));
}

// RG-135, RG-161 : disque plein. Un message, la page reste, et la fermeture attend.
#[test]
fn a_full_disk_is_announced_and_loses_nothing() {
    let folder = TestFolder::new();
    let mut bench = Bench::in_folder(&folder);
    let blocker = folder.path().join(CACHE).join("jwt/writing.tmp");
    fs::create_dir_all(&blocker).expect("blocked disk");
    bench.paste("Token", &token(1));
    bench.wait_for_saving();
    assert!(bench.shows("L'enregistrement a échoué"));
    assert!(read_logs(folder.path()).contains("ERROR content not saved tool=jwt"));
    assert!(!bench.close(Some(KEEP)));
    bench.harness.run();
    bench.settle();
    assert_eq!(bench.tool().token.text(), token(1));

    fs::remove_dir(&blocker).expect("free disk");
    assert!(bench.close(Some(KEEP)));
    let bench = Bench::in_folder(&folder);
    assert_eq!(bench.tool().token.text(), token(1));
}

// RG-124 : la page abîmée est signalée, et la suivante s'ouvre.
#[test]
fn a_damaged_page_is_announced() {
    let folder = TestFolder::new();
    let mut bench = Bench::in_folder(&folder);
    bench.paste("Token", &token(1));
    bench.click("Nouveau");
    bench.paste("Token", &token(2));
    bench.open("Token 1");
    assert!(bench.close(Some(KEEP)));
    let path = folder.path().join("session/jwt/1.json");
    fs::write(&path, "not a page").expect("damaged page");

    let bench = Bench::in_folder(&folder);
    assert_eq!(bench.names(), ["Token 2"]);
    assert_eq!(bench.tool().token.text(), token(2));
    assert!(bench.shows("Pages illisibles : 1"));
    assert!(read_logs(folder.path()).contains("WARN  content unreadable, set aside tool=jwt"));
    let aside = folder.path().join("session/jwt/1.invalid.json");
    assert_eq!(fs::read_to_string(aside).expect("kept file"), "not a page");
}

// RG-98 : la page effacée l'est aussi sur le disque, anciens tokens compris.
#[test]
fn clearing_a_page_clears_its_file() {
    let folder = TestFolder::new();
    let mut bench = Bench::in_folder(&folder);
    bench.paste("Token", &token(1));
    bench.paste_over("Token", &token(2));
    bench.paste("Signature", KEY);
    bench.wait_for_saving();
    assert!(is_on_disk(&folder, &token(1)) && is_on_disk(&folder, KEY));
    bench.click("Effacer la page");
    bench.harness.state_mut().worker.finish();
    for text in [&token(1), &token(2), KEY] {
        assert!(!is_on_disk(&folder, text), "{text}");
    }
    assert!(bench.tool().old_tokens.is_empty());
    bench.focus("Token");
    bench
        .harness
        .key_press_modifiers(Modifiers::COMMAND, Key::Z);
    bench.settle();
    assert!(bench.tool().is_empty());
}

// RG-102, RG-119, RG-121 : la question n'est posée que pour une page non épinglée qui a un contenu.
#[test]
fn the_question_is_only_asked_when_needed() {
    let folder = TestFolder::new();
    let mut bench = Bench::in_folder(&folder);
    assert_eq!(bench.closing(), Closing::default());
    bench.paste("Token", &token(1));
    assert!(bench.closing().asks);
    for on_close in [OnClose::Keep, OnClose::Discard] {
        bench.harness.state_mut().settings.on_close = on_close;
        assert!(!bench.closing().asks, "{on_close:?}");
    }
    bench.harness.state_mut().settings.on_close = OnClose::Ask;
    bench.choose_for("Token 1", "Épingler");
    assert!(!bench.closing().asks);
    // Épinglée, elle est gardée même avec « Ne pas conserver ».
    assert!(bench.close(Some(DISCARD)));
    let bench = Bench::in_folder(&folder);
    assert_eq!(bench.tool().token.text(), token(1));

    // RG-41 : sans dossier modifiable, il n'y a rien à garder.
    let mut bench = Bench::new();
    bench.paste("Token", &token(1));
    assert_eq!(bench.closing(), Closing::default());
    assert!(bench.close(None));
}

// RG-103 : « Ne plus demander » change le réglage.
#[test]
fn my_answer_can_be_remembered() {
    for keeps in [true, false] {
        let folder = TestFolder::new();
        let mut bench = Bench::in_folder(&folder);
        bench.paste("Token", &token(1));
        assert!(bench.close(Some(Answer {
            keeps,
            is_remembered: true,
        })));
        let expected = if keeps {
            OnClose::Keep
        } else {
            OnClose::Discard
        };
        assert_eq!(bench.tool().settings.on_close, expected);
        assert!(bench.harness.state_mut().changed_settings().is_some());
        assert!(bench.harness.state_mut().changed_settings().is_none());
    }
}

// RG-162 : outil pas affiché depuis le lancement.
#[test]
fn an_unused_tool_only_obeys_discard() {
    for on_close in [OnClose::Ask, OnClose::Keep, OnClose::Discard] {
        let folder = TestFolder::new();
        let mut bench = Bench::in_folder(&folder);
        bench.paste("Token", &token(1));
        bench.wait_for_saving();
        drop(bench);
        let app_folder = folder.app_folder();
        let logger = crate::test_bench::logger(&app_folder);
        let mut tool = JwtTool::new(logger, app_folder.writable_root());
        tool.settings.on_close = on_close;
        assert_eq!(tool.closing(Language::French), Closing::default());
        assert!(tool.close(&egui::Context::default(), None));
        let is_there = on_close != OnClose::Discard;
        assert_eq!(is_on_disk(&folder, &token(1)), is_there, "{on_close:?}");
    }
}

// RG-123, RG-140 : une clé qui n'est pas enregistrée n'est jamais écrite, et l'appli prévient.
#[test]
fn a_key_that_is_not_kept_is_announced() {
    let folder = TestFolder::new();
    let mut bench = Bench::in_folder(&folder);
    bench.harness.state_mut().settings.keep_secrets = false;
    bench.paste("Token", &token(1));
    assert_eq!(bench.closing().warning, None);
    bench.paste("Signature", KEY);
    bench.wait_for_saving();
    assert!(!is_on_disk(&folder, KEY));
    assert!(bench.closing().warning.is_some());
    // La page n'est pas affichée : sa clé compte aussi, et revient avec elle.
    bench.click("Nouveau");
    assert!(bench.closing().warning.is_some());
    bench.open("Token 1");
    assert_eq!(bench.tool().secret.text(), KEY);
    // Rien n'est gardé, rien n'est perdu de plus.
    bench.harness.state_mut().settings.on_close = OnClose::Discard;
    assert_eq!(bench.closing().warning, None);
    bench.harness.state_mut().settings.on_close = OnClose::Keep;
    assert!(bench.closing().warning.is_some());
    assert!(bench.close(None));
    assert!(!is_on_disk(&folder, KEY));
    let bench = Bench::in_folder(&folder);
    assert_eq!(bench.tool().token.text(), token(1));
    assert!(bench.tool().secret.text().is_empty());
    // RG-43 : rien n'a mal tourné, donc rien n'est écrit.
    assert!(!folder.path().join(LOGS).exists());
}

// RG-120 : désactiver l'historique ne laisse qu'une page, après confirmation.
#[test]
fn the_history_can_be_disabled() {
    let folder = TestFolder::new();
    let mut bench = Bench::in_folder(&folder);
    bench.paste("Token", &token(1));
    bench.click("Nouveau");
    bench.paste("Token", &token(2));
    bench.leave();
    drop(bench);

    let app_folder = folder.app_folder();
    let logger = crate::test_bench::logger(&app_folder);
    let tool = JwtTool::new(logger, app_folder.writable_root());
    let mut harness = Bench::show_settings(tool);
    let choose = |harness: &mut ToolWindow<JwtTool>, name: &str| {
        let node = harness.get_all_by_label(name).next().expect("a button");
        node.click();
        harness.run();
    };
    switch(&mut harness, "Historique des tokens");
    harness.get_by_label("Désactiver l'historique ?");
    choose(&mut harness, "Annuler");
    assert!(harness.state().settings.has_history);
    // RG-695 : refusé, l'interrupteur n'a pas bougé.
    let history = harness.get_by_role_and_label(Role::Switch, "Historique des tokens");
    assert_eq!(history.accesskit_node().toggled(), Some(Toggled::True));
    assert_eq!(harness.state().session.list.ids().len(), 2);
    switch(&mut harness, "Historique des tokens");
    choose(&mut harness, "Désactiver et supprimer");
    assert!(!harness.state().settings.has_history);
    harness.state_mut().worker.finish();
    assert!(!is_on_disk(&folder, &token(1)) && is_on_disk(&folder, &token(2)));
    let settings = harness.state().settings.clone();
    drop(harness);

    let mut bench = Bench::in_folder(&folder);
    *bench.harness.state_mut().settings = settings;
    bench.harness.run();
    bench.settle();
    assert_eq!(bench.tool().token.text(), token(2));
    assert!(bench.harness.query_by_label("Nouveau").is_none());
    bench.paste_over("Token", &token(3));
    assert!(bench.tool().old_tokens.is_empty());
}

// F-35 : chaque réglage change ce qu'il annonce, et une valeur absente garde son défaut.
#[test]
fn settings_are_saved_and_read_again() {
    let folder = TestFolder::new();
    let app_folder = folder.app_folder();
    let logger = crate::test_bench::logger(&app_folder);
    let tool = JwtTool::new(Arc::clone(&logger), app_folder.writable_root());
    let mut harness = Bench::show_settings(tool);
    assert!(harness.state_mut().changed_settings().is_none());
    for name in ["Conserver", "500 ms"] {
        harness.get_by_label(name).click();
        harness.run();
    }
    switch(&mut harness, "Conserver aussi les secrets et les clés");
    harness.get_by_role(Role::ComboBox).click();
    harness.run();
    harness.get_by_label("Sans limite").scroll_to_me();
    harness.run();
    harness.get_by_label("Sans limite").click();
    harness.run();
    let saved = harness.state_mut().changed_settings().expect("a section");
    let mut tool = JwtTool::new(logger, None);
    tool.load_settings(&saved).expect("valid section");
    let settings = &tool.settings;
    assert_eq!(settings.on_close, OnClose::Keep);
    assert!(!settings.keep_secrets && settings.has_history);
    assert_eq!(settings.update_delay(), Duration::from_millis(500));
    assert_eq!(settings.text_limit(), usize::MAX);
    assert!(tool.changed_settings().is_none());

    let invalid = toml::Value::from("not a table");
    assert_eq!(tool.load_settings(&invalid), Err(InvalidSettings));
    assert_eq!(tool.settings.on_close, OnClose::Keep);
}

// RG-100 : chaque limite, juste en dessous et juste au-dessus. Sans limite, 20 Mo passent.
#[test]
fn the_chosen_limit_applies() {
    let mut bench = Bench::new();
    for size in SIZES.into_iter().filter(|size| *size > 0) {
        bench.harness.state_mut().settings.max_text_kb = size;
        let limit = size_in_bytes(size);
        bench.paste("Token", &"a".repeat(limit + 1));
        assert!(bench.tool().is_empty(), "{size}");
        assert!(bench.shows("Texte trop long"), "{size}");
        bench.paste("Token", &"a".repeat(limit));
        assert_eq!(bench.tool().token.text().len(), limit);
        bench.click("Effacer la page");
    }
    bench.harness.state_mut().settings.max_text_kb = 0;
    let unlimited = size_in_bytes(SIZES.into_iter().max().expect("a size")) + MEGABYTE;
    bench.paste("Token", &"a".repeat(unlimited));
    assert_eq!(bench.tool().token.text().len(), unlimited);
}

// RG-137, RG-138, RG-165, RG-166 : à la taille minimale, rien ne disparaît ni ne sort, panneau
// ouvert ou masqué. Le token ne bouge pas, quels que soient les états.
#[test]
fn everything_fits_at_minimum_size() {
    const BLOCKS: [&str; 4] = ["Token", "Signature", "En-tête", "Contenu"];
    let mut bench = Bench::new();
    let expiring = token_with(&format!("{{\"exp\":{EXPIRY}}}"));
    let top = bench.title("Token").top();
    for text in ["", &token(1), &expiring] {
        if !text.is_empty() {
            bench.paste_over("Token", text);
        }
        for is_open in [true, false] {
            bench.harness.state_mut().settings.is_panel_open = is_open;
            bench.harness.run();
            let areas = BLOCKS.map(|name| bench.area(name));
            for (index, area) in areas.iter().enumerate() {
                let case = format!("{is_open} {}", BLOCKS[index]);
                assert!(area.width() >= 200.0 && area.height() >= 14.0, "{case}");
                assert!(area.right() <= 852.0 && area.bottom() <= 508.0, "{case}");
                for other in &areas[..index] {
                    assert!(!area.intersects(*other), "{case}");
                }
            }
            assert_eq!(bench.title("Token").top(), top, "{is_open} {text}");
            // RG-501 : le contenu et l'en-tête commencent à la même hauteur.
            let [_, _, header, content] = areas;
            assert_eq!(content.top(), header.top(), "{is_open} {text}");
            // RG-168 : les boutons ne couvrent pas le titre.
            let original = "Original : revenir au token collé, sans les modifications";
            let original = bench.harness.get_by_label(original).rect();
            assert!(bench.title("Token").right() <= original.left(), "{is_open}");
            let count = bench.tool().old_tokens.iter().len();
            let previous = format!("Anciens ({count})");
            let previous = bench.harness.get_by_label(&previous).rect();
            let clear = bench.harness.get_by_label("Effacer la page").rect();
            let gap = (previous.center().y - clear.center().y).abs();
            assert!(gap <= 1.5, "{is_open} {text} {gap}");
            assert!(previous.right() <= clear.left(), "{is_open} {text}");
        }
    }
}

// RG-137, RG-715, RG-729 : le bouton du panneau est le premier de la ligne du token, ouvert ou masqué.
#[test]
fn the_panel_comes_back_from_the_line_of_the_token() {
    let mut bench = Bench::new();
    bench.paste("Token", &token(1));
    bench.click("Masquer les pages");
    let button = bench.harness.get_by_label("Afficher les pages").rect();
    let state = format!("{} Signature non vérifiée", icons::SEAL_QUESTION);
    let state = bench.harness.get_by_label(&state).rect();
    let title = bench.title("Token");
    assert!(button.right() <= title.left() && title.right() <= state.left());
    assert!(
        (button.center().y - state.center().y).abs() <= 1.5,
        "{button:?} {state:?}"
    );
    // Les blocs prennent toute la largeur : le bouton ne leur réserve pas de colonne.
    assert!((bench.title("Contenu").left() - button.left()).abs() <= 8.0);
    bench.click("Afficher les pages");
    assert!(bench.harness.query_by_label("Masquer les pages").is_some());
    assert!(bench.harness.query_by_label("Nouveau").is_some());
}

// RG-166, RG-503 : le secret tient sur une ligne, l'en-tête prend le reste, et un message ne le cache
// pas.
#[test]
fn the_secret_takes_one_line_by_default() {
    let mut bench = Bench::new();
    let line = bench.harness.ctx.global_style().text_styles[&egui::TextStyle::Monospace].size;
    let secret = bench.area("Signature").height();
    assert!((line..1.8 * line).contains(&secret), "{secret}");
    let header_height = bench.area("En-tête").height();
    assert!(header_height > 100.0, "{header_height}");
    bench.paste("Token", &token(1));
    bench.paste("Signature", "court");
    assert!(bench.shows("Signer avec cette clé"));
    assert!((bench.area("Signature").height() - secret).abs() <= 1.0);
    assert!(bench.area("En-tête").height() < header_height);
    let sign = bench.harness.get_by_label("Signer avec cette clé").rect();
    assert!(sign.bottom() < 508.0, "{sign:?}");
}

// RG-169 : un double-clic sur une page la renomme, affichée ou non, sans l'épingler.
#[test]
fn a_double_click_renames_a_page() {
    let folder = TestFolder::new();
    let mut bench = Bench::in_folder(&folder);
    bench.paste("Token", &token(1));
    bench.click("Nouveau");
    for (old, new) in [("Token 2", "Client B"), ("Token 1", "Client A")] {
        let at = bench.row(old);
        bench.double_click(at);
        bench.settle();
        bench
            .harness
            .key_press_modifiers(Modifiers::COMMAND, Key::A);
        bench.harness.run();
        bench.harness.event(Input::Text(new.to_owned()));
        bench.harness.run();
        bench.harness.key_press(Key::Enter);
        bench.harness.run();
        assert_eq!(bench.current(), new);
    }
    assert_eq!(bench.names(), ["Client A", "Client B"]);
    assert_eq!(bench.tool().token.text(), token(1));
    assert!(!bench.shows(icons::PUSH_PIN));
}

// RG-167 : l'épingle est à la couleur du thème, le nom garde la sienne.
#[test]
fn the_pin_is_colored() {
    let folder = TestFolder::new();
    let mut bench = Bench::in_folder(&folder);
    assert!(!bench.shows(icons::PUSH_PIN));
    bench.choose_for("Token 1", "Épingler");
    let accent = bench.harness.ctx.global_style().visuals.selection.bg_fill;
    assert_eq!(bench.color_of(icons::PUSH_PIN), accent);
    assert_ne!(bench.color_of("Token 1"), accent);
}

// RG-137, RG-138 : les tailles et le panneau sont retenus, le double-clic remet la taille d'origine.
#[test]
fn sizes_are_remembered() {
    let mut bench = Bench::new();
    let divider = |bench: &Bench| {
        let at = bench.row("Token 1");
        // Le trait est juste après le cadre du panneau.
        pos2(
            f32::from(bench.tool().settings.sizes.panel.unwrap_or(200)) * 0.842 + 5.0,
            at.y + 200.0,
        )
    };
    let from = divider(&bench);
    bench.drag(from, from + vec2(60.0, 0.0));
    let wide = bench.tool().settings.sizes.panel.expect("a chosen size");
    assert!(wide > 250, "{wide}");
    // Tiré trop loin, il s'arrête : les blocs gardent leur place.
    let from = divider(&bench);
    bench.drag(from, pos2(840.0, from.y));
    assert!(bench.area("Contenu").width() >= 200.0);
    bench.click("Masquer les pages");
    assert!(bench.harness.query_by_label("Nouveau").is_none());

    let saved = bench.harness.state_mut().changed_settings().expect("sizes");
    let mut bench = Bench::new();
    bench
        .harness
        .state_mut()
        .load_settings(&saved)
        .expect("valid");
    bench.harness.run();
    assert!(bench.harness.query_by_label("Nouveau").is_none());
    bench.click("Afficher les pages");
    assert!(bench.tool().settings.sizes.panel > Some(wide));
    let at = divider(&bench);
    bench.double_click(at);
    assert_eq!(bench.tool().settings.sizes.panel, None);
}

// RG-117 : l'état des pages change avec le temps, sans action ni image inutile.
#[test]
fn the_list_follows_the_time() {
    let mut bench = Bench::new();
    bench.paste("Token", &token_with(&format!("{{\"exp\":{EXPIRY}}}")));
    bench.click("Nouveau");
    assert!(bench.shows("HS256 · en cours"));
    bench.now.set(EXPIRY - 10);
    bench.harness.run();
    let next = bench.next_image();
    assert!(
        (Duration::from_secs(10)..Duration::from_secs(11)).contains(&next),
        "{next:?}"
    );
    bench.now.set(EXPIRY);
    bench.harness.run();
    assert!(bench.shows("HS256 · expiré"));
    assert_eq!(bench.next_image(), Duration::MAX);
}

// RG-142, RG-144, RG-145, RG-147 : vingt changements de page et d'outil pendant de gros calculs,
// puis fermer.
#[test]
fn changing_page_during_a_computation_is_safe() {
    let counters = Arc::new((AtomicUsize::new(0), AtomicUsize::new(0)));
    let seen = Arc::clone(&counters);
    let worker = Worker::new(move |request: Request, cancel: &Cancel| {
        let (running, most) = &*counters;
        most.fetch_max(running.fetch_add(1, Ordering::SeqCst) + 1, Ordering::SeqCst);
        let slow = (0..100).try_for_each(|_| {
            thread::sleep(Duration::from_millis(5));
            cancel.check()
        });
        let result = slow.and_then(|()| analysis::run(request, cancel));
        running.fetch_sub(1, Ordering::SeqCst);
        result
    });
    let folder = TestFolder::new();
    let mut bench = Bench::with(worker, &folder.app_folder());
    bench.focus("Token");
    bench.harness.event(Input::Paste(token(1)));
    bench.harness.run();
    let at = bench.harness.get_by_label("Nouveau").rect().center();
    bench.click_at(at);
    bench.focus("Token");
    bench.harness.event(Input::Paste(token(2)));
    bench.harness.run();
    for number in 0..20 {
        let name = if number % 2 == 0 {
            "Token 1"
        } else {
            "Token 2"
        };
        let at = bench.row(name);
        bench.click_at(at);
        assert_eq!(bench.current(), name);
        assert_eq!(bench.tool().token.text(), token(1 + number % 2));
        bench.leave();
        assert!(bench.tool().is_empty() && !bench.tool().is_waiting());
        bench.harness.run();
        assert_eq!(bench.tool().token.text(), token(1 + number % 2));
    }
    // Fermer n'attend pas le calcul, et tout est sur le disque.
    assert!(bench.tool().is_waiting());
    let start = Instant::now();
    assert!(bench.close(Some(KEEP)));
    assert!(start.elapsed() < Duration::from_millis(300));
    assert!(bench.tool().is_empty());
    assert_eq!(seen.1.load(Ordering::SeqCst), 1);
    let mut bench = Bench::in_folder(&folder);
    assert_eq!(bench.tool().token.text(), token(2));
    bench.open("Token 1");
    assert_eq!(bench.tool().token.text(), token(1));
    assert!(bench.shows("HS256 · sans expiration"));
}
