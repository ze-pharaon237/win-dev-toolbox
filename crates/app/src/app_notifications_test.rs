//! Les notifications, vues de l'appli (F-12, RG-31 à RG-35, RG-67, RG-279), avec de faux outils.

use std::{cell::RefCell, rc::Rc};

use eframe::egui::{ViewportId, accesskit::Role};
use egui_kittest::{Harness, kittest::Queryable};

use super::{
    app_test::{click, click_tab, open_section, open_tab, open_with_tools},
    *,
};
use crate::core::notifications::{News, NewsText, Outcome};

/// Ce que l'outil fait, choisi par le test.
#[derive(Default)]
struct Script {
    news: Option<News>,
    is_working: bool,
}

struct BusyTool(&'static str, Rc<RefCell<Script>>);

impl Tool for BusyTool {
    fn icon(&self) -> &'static str {
        egui_phosphor::regular::KEY
    }
    fn name(&self, _language: Language) -> &str {
        self.0
    }
    fn description(&self, _language: Language) -> &str {
        ""
    }
    fn ui(&mut self, ui: &mut egui::Ui, _language: Language) {
        ui.label(format!("page de {}", self.0));
    }
    fn settings_name(&self) -> Option<&'static str> {
        Some(self.0)
    }
    fn settings_tabs(&self, _language: Language) -> Vec<&'static str> {
        vec!["Un", "Deux"]
    }
    fn follow(&mut self, _ctx: &egui::Context) -> Option<News> {
        self.1.borrow_mut().news.take()
    }
    fn is_working(&self) -> bool {
        self.1.borrow().is_working
    }
}

struct Bench {
    scripts: [Rc<RefCell<Script>>; 2],
    harness: Harness<'static, App>,
}

const MESSAGE: &str = "Afficher le résultat";

impl Bench {
    /// Deux outils, « Alpha » et « Beta », et l'accueil affiché.
    fn new() -> Self {
        let scripts: [Rc<RefCell<Script>>; 2] = Default::default();
        let tools: Vec<Box<dyn Tool>> = vec![
            Box::new(BusyTool("Alpha", Rc::clone(&scripts[0]))),
            Box::new(BusyTool("Beta", Rc::clone(&scripts[1]))),
        ];
        let folder = AppFolder::new(None);
        let mut harness = open_with_tools(folder, |_| tools, 900.0, Arc::default());
        harness.state_mut().notices.clear();
        harness.run_steps(2);
        Self { scripts, harness }
    }

    /// L'outil termine quelque chose. Rend vrai si l'icône de l'appli clignote (RG-34).
    fn finish(&mut self, tool: usize, news: News) -> bool {
        self.scripts[tool].borrow_mut().news = Some(news);
        self.harness.step();
        let output = &self.harness.output().viewport_output[&ViewportId::ROOT];
        let mut commands = output.commands.iter();
        let flashes = commands.any(|c| matches!(c, ViewportCommand::RequestUserAttention(_)));
        self.harness.run_steps(3);
        flashes
    }

    fn set_in_front(&mut self, is_in_front: bool) {
        let viewports = &mut self.harness.input_mut().viewports;
        viewports.entry(ViewportId::ROOT).or_default().focused = Some(is_in_front);
        self.harness.run_steps(3);
    }

    /// Le panneau a aussi un titre : seul le bouton est cliqué.
    fn click_bell(&mut self, label: &str) {
        let bell = self.harness.get_by_role_and_label(Role::Button, label);
        bell.click();
        self.harness.run_steps(4);
    }

    fn has(&self, text: &str) -> bool {
        let mut found = self.harness.query_all_by_label_contains(text);
        found.next().is_some()
    }

    fn unread(&self) -> usize {
        self.harness.state().notifications.unread()
    }

    fn count(&self) -> usize {
        self.harness.state().notifications.all().len()
    }
}

fn news() -> News {
    News::new(Outcome::Success, |language| NewsText {
        title: match language {
            Language::French => "Beta : terminé".to_owned(),
            Language::English => "Beta: done".to_owned(),
        },
        detail: "3 fichiers".to_owned(),
    })
}

// RG-31, RG-32, RG-33 : ailleurs dans l'appli. Le message ouvre l'outil, et tout devient lu.
#[test]
fn a_result_elsewhere_is_announced_and_opens_its_tool() {
    let mut bench = Bench::new();
    // La fenêtre est devant : son icône ne clignote pas.
    assert!(!bench.finish(1, news()));
    assert!(bench.has("Beta : terminé") && bench.has("3 fichiers"));
    assert!(bench.has("Notifications : 1 non lue"));
    assert!(bench.has("Beta, résultat disponible"));
    assert!(!bench.has("Alpha, résultat"));

    let message = bench.harness.get_by_label_contains(MESSAGE);
    message.click();
    bench.harness.run_steps(4);
    assert_eq!(bench.harness.state().view, View::Tool(1));
    assert!(bench.has("page de Beta"));
    assert!(!bench.has(MESSAGE) && !bench.has("non lue") && !bench.has("résultat disponible"));
    // Lue, elle reste dans la cloche.
    assert_eq!((bench.count(), bench.unread()), (1, 0));
}

// RG-31, RG-279 : l'outil est sous mes yeux, il n'y a rien à annoncer.
#[test]
fn a_result_on_the_shown_tool_is_not_announced() {
    let mut bench = Bench::new();
    click_tab(&mut bench.harness, "Beta");
    assert!(!bench.finish(1, news()));
    assert!(!bench.has(MESSAGE));
    assert_eq!(bench.count(), 0);
    assert!(!bench.has("résultat disponible"));
}

// RG-31, RG-34, RG-279 : l'outil est affiché, mais la fenêtre est derrière une autre ou réduite.
#[test]
fn a_result_behind_another_window_is_read_when_it_comes_back() {
    let mut bench = Bench::new();
    click_tab(&mut bench.harness, "Beta");
    bench.set_in_front(false);
    assert!(bench.finish(1, news()));
    assert!(bench.has(MESSAGE) && bench.has("résultat disponible"));
    assert_eq!(bench.unread(), 1);
    // RG-320 : il attend mon retour, sans limite de temps.
    bench.harness.run_steps(400);
    assert!(bench.has(MESSAGE));
    bench.set_in_front(true);
    assert_eq!((bench.count(), bench.unread()), (1, 0));
    assert!(!bench.has(MESSAGE) && !bench.has("résultat disponible"));

    let viewports = &mut bench.harness.input_mut().viewports;
    viewports.entry(ViewportId::ROOT).or_default().minimized = Some(true);
    bench.harness.run_steps(2);
    assert!(bench.finish(1, news()));
}

// RG-32 : le panneau ne rend rien lu. Une notification cliquée ouvre son outil.
#[test]
fn the_bell_keeps_the_notifications() {
    let mut bench = Bench::new();
    bench.click_bell("Notifications");
    assert!(bench.has("Aucune notification."));
    bench.click_bell("Notifications");
    bench.finish(1, news());
    bench.finish(0, news());
    // RG-320 : le message s'efface seul.
    bench.harness.run_steps(200);
    assert!(!bench.has(MESSAGE));

    let bell = "Notifications : 2 non lues";
    bench.click_bell(bell);
    assert_eq!(bench.unread(), 2);
    let rows = bench.harness.get_all_by_role(Role::Button);
    let is_row = |label: &str| label.contains("Beta : terminé") && label.contains("Non lue");
    let rows: Vec<_> = rows
        .filter(|row| {
            let label = egui_kittest::kittest::NodeT::accesskit_node(row).label();
            label.is_some_and(|label| is_row(&label))
        })
        .collect();
    assert_eq!(rows.len(), 2);
    // La plus récente est en premier : la seconde est celle de « Beta ».
    rows[1].click();
    drop(rows);
    bench.harness.run_steps(4);
    assert_eq!(bench.harness.state().view, View::Tool(1));
    assert_eq!(bench.unread(), 1);
    assert!(bench.has("Alpha, résultat disponible"));
}

// RG-67 : sans notification, le repère et le clignotement restent.
#[test]
fn a_silent_tool_only_marks_its_tab_and_flashes() {
    let mut bench = Bench::new();
    bench.set_in_front(false);
    let mut silent = news();
    silent.is_silent = true;
    assert!(bench.finish(1, silent));
    assert!(bench.has("Beta, résultat disponible"));
    assert!(!bench.has(MESSAGE));
    assert_eq!(bench.count(), 0);
}

// RG-33, RG-322 : pendant le travail, même onglet réduit.
#[test]
fn a_working_tool_is_marked() {
    let mut bench = Bench::new();
    assert!(!bench.has("en cours"));
    bench.scripts[0].borrow_mut().is_working = true;
    bench.harness.run_steps(2);
    assert!(bench.has("Alpha, en cours") && !bench.has("Beta, en cours"));
}

// RG-321, RG-495, RG-710 : un onglet des réglages d'un outil montre aussi certains de ses résultats.
#[test]
fn the_settings_of_a_tool_show_some_results() {
    let mut bench = Bench::new();
    let base = || {
        let mut base = news();
        base.settings_tab = Some(1);
        base
    };
    open_section(&mut bench.harness, "Beta");
    open_tab(&mut bench.harness, "Deux");
    assert!(!bench.finish(1, base()));
    assert_eq!(bench.count(), 0);
    // Un scan, lui, ne s'y voit pas.
    bench.finish(1, news());
    assert_eq!(bench.unread(), 1);
    // Une autre rubrique ne montre pas ce résultat, même celle d'un autre outil. Un autre onglet non plus.
    open_section(&mut bench.harness, "Apparence");
    bench.finish(1, base());
    open_section(&mut bench.harness, "Alpha");
    open_tab(&mut bench.harness, "Deux");
    assert_eq!(bench.unread(), 2);
    open_section(&mut bench.harness, "Beta");
    assert_eq!(bench.unread(), 1);
    open_tab(&mut bench.harness, "Un");
    bench.finish(1, base());
    bench.finish(1, base());
    assert_eq!(bench.unread(), 3);
    click(&mut bench.harness, "Accueil");
    click(&mut bench.harness, "Réglages");
    assert_eq!(bench.unread(), 3);
    open_section(&mut bench.harness, "Beta");
    assert_eq!(bench.unread(), 3);
    open_tab(&mut bench.harness, "Deux");
    bench.harness.run_steps(2);
    assert_eq!(bench.unread(), 1);
}

// La langue change après coup : la cloche suit.
#[test]
fn notifications_follow_the_language() {
    let mut bench = Bench::new();
    bench.finish(1, news());
    bench.harness.state_mut().store.values.language = Some(Language::English);
    bench.harness.run_steps(3);
    assert!(bench.has("Beta: done") && bench.has("Notifications: 1 unread"));
}
